//! PostgreSQL implementation of [`MessagingAdminStore`].

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{Duration, NaiveDate, Utc};
use sdkwork_messaging_delivery_service::EncodedMessagingSecret;
use sdkwork_utils_rust::{sha256_hash, uuid};
use sqlx::{PgPool, Row};

use crate::application::messaging_secret_codec::{
    AesGcmMessagingSecretCodec, MessagingSecretCodec, MessagingSecretContext,
};
use crate::application::provider_defaults::{
    email_provider_default, email_provider_priority, preset_config, sms_provider_default,
    sms_provider_priority,
};
use crate::infrastructure::runtime_id::{LocalMonotonicIdGenerator, MessageIdGenerator};
use crate::ports::{
    mask_secret, mask_target, AnnouncementItem, CreateEmailAccountCommand,
    CreateEmailSenderCommand, CreateNotificationCommand, CreateSmsAccountCommand,
    CreateSmsSignatureCommand, CreateTemplateCommand, EmailAccountItem, EmailSendRuleItem,
    EmailSendRuleStep, EmailSenderItem, MessagingAdminStore, MessagingAdminSubject,
    MessagingDashboardChannel, MessagingDashboardProvider, MessagingDashboardScenario,
    MessagingDashboardStatus, MessagingDashboardSummary, MessagingDashboardTotals,
    MessagingDashboardTrendPoint, MessagingPage, MessagingSendAttemptItem,
    MessagingSendRecordDetail, MessagingSendRecordItem, NotificationItem, OutboundMessageItem,
    ProviderInitialization, PublishAnnouncementCommand, PushMessageItem,
    SendOutboundMessageCommand, SendPushMessageCommand, SendRecordFilter, SmsAccountItem,
    SmsSendRuleItem, SmsSendRuleStep, SmsSignatureItem, StoreError, SyncTemplateProvidersCommand,
    TemplateItem, TemplateProviderBindingItem, TemplateProviderSyncResult,
    UpdateEmailAccountCommand, UpdateEmailSendRuleCommand, UpdateEmailSenderCommand,
    UpdateSmsAccountCommand, UpdateSmsSendRuleCommand, UpdateSmsSignatureCommand,
    UpdateTemplateCommand, UpdateTemplateProviderCommand, UpdateVerificationPolicyCommand,
    VerificationPolicyItem, SEND_RULE_SCENARIOS,
};

pub struct PostgresMessagingAdminStore {
    pool: PgPool,
    id_generator: Arc<dyn MessageIdGenerator>,
    secret_codec: Arc<dyn MessagingSecretCodec + Send + Sync>,
}

impl PostgresMessagingAdminStore {
    pub fn new(pool: PgPool) -> Self {
        Self::with_id_generator(pool, Arc::new(LocalMonotonicIdGenerator::new()))
    }

    /// Production wiring: pass the platform allocator's generator
    /// (§6.1/DB049). `with_codec` and `new` fall back to the local
    /// monotonic generator for tests and tooling.
    pub fn with_id_generator(pool: PgPool, id_generator: Arc<dyn MessageIdGenerator>) -> Self {
        Self {
            pool,
            id_generator,
            secret_codec: Arc::new(AesGcmMessagingSecretCodec::from_env()),
        }
    }

    pub fn with_codec(
        pool: PgPool,
        secret_codec: Arc<dyn MessagingSecretCodec + Send + Sync>,
    ) -> Self {
        Self::with_id_generator(pool, Arc::new(LocalMonotonicIdGenerator::new()))
            .with_codec_inner(secret_codec)
    }

    fn with_codec_inner(
        mut self,
        secret_codec: Arc<dyn MessagingSecretCodec + Send + Sync>,
    ) -> Self {
        self.secret_codec = secret_codec;
        self
    }

    fn next_id(&self) -> i64 {
        self.id_generator.next_id()
    }

    fn channel_secret_context(
        &self,
        subject: &MessagingAdminSubject,
        channel: &str,
    ) -> MessagingSecretContext {
        MessagingSecretContext {
            tenant_id: subject.tenant_id,
            organization_id: subject.organization_id,
            channel: channel.to_owned(),
        }
    }

    fn mask_from_fingerprint(&self, fingerprint: &str) -> String {
        if fingerprint.len() <= 12 {
            "********".to_owned()
        } else {
            format!("********{}", &fingerprint[fingerprint.len() - 6..])
        }
    }

    async fn email_account_item(
        &self,
        subject: &MessagingAdminSubject,
        row: sqlx::postgres::PgRow,
    ) -> Result<EmailAccountItem, StoreError> {
        let key_id: Option<String> = row.get("secret_key_id");
        let ciphertext: Option<String> = row.get("secret_ciphertext");
        let fingerprint: Option<String> = row.get("secret_fingerprint");
        let key_display_masked = self
            .resolve_channel_mask(
                subject,
                "email",
                key_id.as_deref(),
                ciphertext.as_deref(),
                fingerprint.as_deref(),
            )
            .await;
        Ok(EmailAccountItem {
            id: row.get::<i64, _>("id").to_string(),
            name: row.get("name"),
            provider: row.get("provider"),
            config: row.get("config_json"),
            has_secret: fingerprint.is_some(),
            key_display_masked,
            enabled: row.get("enabled"),
            receive_enabled: row.get("receive_enabled"),
            provider_account_id: None,
            provider_account_ready: false,
            version: row.get::<i64, _>("version").to_string(),
            created_at: rfc3339(row.get("created_at")),
            updated_at: rfc3339(row.get("updated_at")),
        })
    }

    /// Fills the cloud-account binding columns for already-mapped email accounts.
    ///
    /// The binding is read separately so the account list/create/update queries
    /// keep their existing projection and `RETURNING` shape; one extra query per
    /// page is far cheaper than duplicating a 12-column list four times.
    async fn hydrate_email_account_bindings(
        &self,
        subject: &MessagingAdminSubject,
        items: &mut [EmailAccountItem],
    ) -> Result<(), StoreError> {
        if items.is_empty() {
            return Ok(());
        }
        let ids: Vec<i64> = items
            .iter()
            .filter_map(|item| item.id.parse::<i64>().ok())
            .collect();
        if ids.is_empty() {
            return Ok(());
        }
        let rows = sqlx::query(
            "SELECT id, provider_account_id, \
                    CASE WHEN provider_account_id IS NULL THEN NULL \
                         ELSE messaging_provider_account_ready(provider_account_id) \
                    END AS provider_account_ready \
             FROM messaging_email_account \
             WHERE tenant_id = $1 AND organization_id = $2 AND id = ANY($3)",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(&ids)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let mut by_id: HashMap<i64, (Option<String>, bool)> = HashMap::with_capacity(rows.len());
        for row in rows {
            by_id.insert(
                row.get::<i64, _>("id"),
                (
                    row.get::<Option<String>, _>("provider_account_id"),
                    row.get::<Option<bool>, _>("provider_account_ready")
                        .unwrap_or(false),
                ),
            );
        }
        for item in items.iter_mut() {
            if let Ok(id) = item.id.parse::<i64>() {
                if let Some((account_id, ready)) = by_id.get(&id) {
                    item.provider_account_id = account_id.clone();
                    item.provider_account_ready = *ready;
                }
            }
        }
        Ok(())
    }

    async fn sms_account_item(
        &self,
        subject: &MessagingAdminSubject,
        row: sqlx::postgres::PgRow,
    ) -> Result<SmsAccountItem, StoreError> {
        let key_id: Option<String> = row.get("secret_key_id");
        let ciphertext: Option<String> = row.get("secret_ciphertext");
        let fingerprint: Option<String> = row.get("secret_fingerprint");
        let key_display_masked = self
            .resolve_channel_mask(
                subject,
                "sms",
                key_id.as_deref(),
                ciphertext.as_deref(),
                fingerprint.as_deref(),
            )
            .await;
        Ok(SmsAccountItem {
            id: row.get::<i64, _>("id").to_string(),
            name: row.get("name"),
            provider: row.get("provider"),
            config: row.get("config_json"),
            has_secret: fingerprint.is_some(),
            key_display_masked,
            enabled: row.get("enabled"),
            provider_account_id: None,
            provider_account_ready: false,
            version: row.get::<i64, _>("version").to_string(),
            created_at: rfc3339(row.get("created_at")),
            updated_at: rfc3339(row.get("updated_at")),
        })
    }

    /// Fills cloud-account binding columns for already-mapped SMS accounts.
    async fn hydrate_sms_account_bindings(
        &self,
        subject: &MessagingAdminSubject,
        items: &mut [SmsAccountItem],
    ) -> Result<(), StoreError> {
        if items.is_empty() {
            return Ok(());
        }
        let ids: Vec<i64> = items
            .iter()
            .filter_map(|item| item.id.parse::<i64>().ok())
            .collect();
        if ids.is_empty() {
            return Ok(());
        }
        let rows = sqlx::query(
            "SELECT id, provider_account_id, \
                    CASE WHEN provider_account_id IS NULL THEN NULL \
                         ELSE messaging_provider_account_ready(provider_account_id) \
                    END AS provider_account_ready \
             FROM messaging_sms_account \
             WHERE tenant_id = $1 AND organization_id = $2 AND id = ANY($3)",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(&ids)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let mut by_id: HashMap<i64, (Option<String>, bool)> = HashMap::with_capacity(rows.len());
        for row in rows {
            by_id.insert(
                row.get::<i64, _>("id"),
                (
                    row.get::<Option<String>, _>("provider_account_id"),
                    row.get::<Option<bool>, _>("provider_account_ready")
                        .unwrap_or(false),
                ),
            );
        }
        for item in items.iter_mut() {
            if let Ok(id) = item.id.parse::<i64>() {
                if let Some((account_id, ready)) = by_id.get(&id) {
                    item.provider_account_id = account_id.clone();
                    item.provider_account_ready = *ready;
                }
            }
        }
        Ok(())
    }

    fn encode_channel_secret(
        &self,
        subject: &MessagingAdminSubject,
        channel: &str,
        secret: Option<&String>,
    ) -> Result<Option<EncodedMessagingSecret>, StoreError> {
        match secret {
            Some(secret) if secret.trim().is_empty() => Ok(None),
            Some(secret) => {
                let context = self.channel_secret_context(subject, channel);
                self.secret_codec
                    .encode(&context, secret)
                    .map(Some)
                    .map_err(StoreError::Invalid)
            }
            None => Ok(None),
        }
    }

    /// Classifies a failed conditional update (§17): version mismatch on a
    /// live row is a conflict; a missing/soft-deleted row is not-found.
    /// `table` only ever receives this module's own table-name constants.
    async fn version_conflict_or_missing(
        &self,
        table: &str,
        id: i64,
        subject: &MessagingAdminSubject,
        label: &str,
    ) -> StoreError {
        // Table is matched against a static whitelist, keeping every SQL
        // string here a compile-time constant (no dynamic SQL audit needed).
        let sql: &str = match table {
            "messaging_email_account" => {
                "SELECT 1 FROM messaging_email_account WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL"
            }
            "messaging_email_sender" => {
                "SELECT 1 FROM messaging_email_sender WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL"
            }
            "messaging_sms_account" => {
                "SELECT 1 FROM messaging_sms_account WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL"
            }
            "messaging_sms_signature" => {
                "SELECT 1 FROM messaging_sms_signature WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL"
            }
            other => return StoreError::Unavailable(format!("unknown table `{other}`")),
        };
        match sqlx::query(sql)
            .bind(id)
            .bind(subject.tenant_id)
            .bind(subject.organization_id)
            .fetch_optional(&self.pool)
            .await
        {
            Ok(Some(_)) => StoreError::Conflict(format!(
                "{label} was modified concurrently; reload and retry"
            )),
            Ok(None) => StoreError::NotFound(format!("{label} not found")),
            Err(error) => StoreError::Unavailable(error.to_string()),
        }
    }

    async fn resolve_channel_mask(
        &self,
        subject: &MessagingAdminSubject,
        channel: &str,
        key_id: Option<&str>,
        ciphertext: Option<&str>,
        fingerprint: Option<&str>,
    ) -> String {
        let context = self.channel_secret_context(subject, channel);
        match (key_id, ciphertext) {
            (Some(key_id), Some(ciphertext)) => {
                match self.secret_codec.decode(&context, key_id, ciphertext) {
                    Ok(plaintext) => mask_secret(&plaintext),
                    Err(_) => fingerprint
                        .map(|value| self.mask_from_fingerprint(value))
                        .unwrap_or_else(|| "********".to_owned()),
                }
            }
            _ => "********".to_owned(),
        }
    }

    async fn load_email_sender(
        &self,
        subject: &MessagingAdminSubject,
        sender_id: i64,
    ) -> Result<EmailSenderItem, StoreError> {
        let row = sqlx::query(
            "SELECT s.id, s.account_id, a.name AS account_name, s.from_address, s.from_name, s.enabled, s.version, s.created_at, s.updated_at \
             FROM messaging_email_sender s \
             JOIN messaging_email_account a ON a.id = s.account_id \
             WHERE s.id = $1 AND s.tenant_id = $2 AND s.organization_id = $3 AND s.deleted_at IS NULL",
        )
        .bind(sender_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| StoreError::NotFound("email sender not found".to_owned()))?;
        email_sender_item_from_row(row).map_err(|error| StoreError::Unavailable(error.to_string()))
    }

    /// Resolves stored steps into routing steps in chain order.
    /// Identities that disappeared (soft-deleted) are pruned from the view.
    async fn resolve_email_chain(
        &self,
        subject: &MessagingAdminSubject,
        steps: &[StoredSendRuleStep],
    ) -> Result<Vec<EmailSendRuleStep>, StoreError> {
        if steps.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<i64> = steps.iter().map(|step| step.id).collect();
        let rows = sqlx::query(
            "SELECT s.id, s.account_id, a.name AS account_name, s.from_address, s.from_name, s.enabled, \
                    a.enabled AS account_enabled, (a.secret_ciphertext IS NOT NULL) AS has_secret, \
                    a.provider_account_id, \
                    (a.secret_ciphertext IS NOT NULL \
                     OR messaging_provider_account_ready(a.provider_account_id)) AS credentials_ready \
             FROM messaging_email_sender s \
             JOIN messaging_email_account a ON a.id = s.account_id \
             WHERE s.tenant_id = $1 AND s.organization_id = $2 AND s.id = ANY($3) AND s.deleted_at IS NULL",        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(&ids)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let mut by_id: HashMap<i64, sqlx::postgres::PgRow> = rows
            .into_iter()
            .map(|row| (row.get::<i64, _>("id"), row))
            .collect();
        let mut chain = Vec::with_capacity(steps.len());
        for step in steps {
            if let Some(row) = by_id.remove(&step.id) {
                chain.push(EmailSendRuleStep {
                    sender_id: step.id.to_string(),
                    account_id: row.get::<i64, _>("account_id").to_string(),
                    account_name: row.get("account_name"),
                    from_address: row.get("from_address"),
                    from_name: row.get("from_name"),
                    identity_enabled: row.get("enabled"),
                    account_enabled: row.get("account_enabled"),
                    has_secret: row.get("has_secret"),
                    step_enabled: step.enabled,
                    provider_account_id: row.get::<Option<String>, _>("provider_account_id"),
                    credentials_ready: row
                        .get::<Option<bool>, _>("credentials_ready")
                        .unwrap_or(false),
                });
            }
        }
        Ok(chain)
    }
    async fn load_sms_signature(
        &self,
        subject: &MessagingAdminSubject,
        signature_id: i64,
    ) -> Result<SmsSignatureItem, StoreError> {
        let row = sqlx::query(
            "SELECT s.id, s.account_id, a.name AS account_name, s.sign_name, s.enabled, s.version, s.created_at, s.updated_at, \
                    s.provider_account_id, s.is_default, \
                    CASE WHEN s.provider_account_id IS NULL THEN NULL \
                         ELSE messaging_provider_account_ready(s.provider_account_id) \
                    END AS provider_account_ready \
             FROM messaging_sms_signature s \
             JOIN messaging_sms_account a ON a.id = s.account_id \
             WHERE s.id = $1 AND s.tenant_id = $2 AND s.organization_id = $3 AND s.deleted_at IS NULL",
        )
        .bind(signature_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| StoreError::NotFound("sms signature not found".to_owned()))?;
        sms_signature_item_from_row(row).map_err(|error| StoreError::Unavailable(error.to_string()))
    }

    async fn resolve_sms_chain(
        &self,
        subject: &MessagingAdminSubject,
        steps: &[StoredSendRuleStep],
    ) -> Result<Vec<SmsSendRuleStep>, StoreError> {
        if steps.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<i64> = steps.iter().map(|step| step.id).collect();
        let rows = sqlx::query(
            "SELECT s.id, s.account_id, a.name AS account_name, s.sign_name, s.enabled, \
                    a.enabled AS account_enabled, (a.secret_ciphertext IS NOT NULL) AS has_secret, \
                    s.provider_account_id, \
                    a.provider_account_id AS account_provider_account_id, \
                    (a.secret_ciphertext IS NOT NULL \
                     OR messaging_provider_account_ready(s.provider_account_id) \
                     OR messaging_provider_account_ready(a.provider_account_id)) AS credentials_ready \
             FROM messaging_sms_signature s \
             JOIN messaging_sms_account a ON a.id = s.account_id \
             WHERE s.tenant_id = $1 AND s.organization_id = $2 AND s.id = ANY($3) AND s.deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(&ids)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let mut by_id: HashMap<i64, sqlx::postgres::PgRow> = rows
            .into_iter()
            .map(|row| (row.get::<i64, _>("id"), row))
            .collect();
        let mut chain = Vec::with_capacity(steps.len());
        for step in steps {
            if let Some(row) = by_id.remove(&step.id) {
                chain.push(SmsSendRuleStep {
                    signature_id: step.id.to_string(),
                    account_id: row.get::<i64, _>("account_id").to_string(),
                    account_name: row.get("account_name"),
                    sign_name: row.get("sign_name"),
                    identity_enabled: row.get("enabled"),
                    account_enabled: row.get("account_enabled"),
                    has_secret: row.get("has_secret"),
                    step_enabled: step.enabled,
                    provider_account_id: row.get::<Option<String>, _>("provider_account_id"),
                    credentials_ready: row
                        .get::<Option<bool>, _>("credentials_ready")
                        .unwrap_or(false),
                });
            }
        }
        Ok(chain)
    }
}

/// Escapes PostgreSQL `LIKE` metacharacters so a keyword search matches the
/// literal operator input instead of turning into a wildcard query.
fn escape_like_pattern(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

/// Strips HTML tags and collapses whitespace into a plain-text rendering.
fn strip_html_text(body: &str) -> String {
    let mut text = String::with_capacity(body.len());
    let mut in_tag = false;
    for character in body.chars() {
        match character {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(character),
            _ => {}
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One-line preview for a send record. HTML-heavy email bodies collapse to a
/// short plain-text excerpt; the full body stays on the record detail.
fn body_preview(body: &str) -> String {
    let collapsed = strip_html_text(body);
    let mut chars = collapsed.chars();
    let preview: String = chars.by_ref().take(160).collect();
    if chars.next().is_some() {
        format!("{preview}…")
    } else {
        preview
    }
}

fn send_record_item_from_row(row: &sqlx::postgres::PgRow) -> MessagingSendRecordItem {
    let body: String = row.get("body");
    MessagingSendRecordItem {
        id: row.get::<i64, _>("id").to_string(),
        channel: row.get("channel"),
        target_masked: row.get("target_masked"),
        subject: row.get("subject"),
        body: body.clone(),
        body_text: strip_html_text(&body),
        body_preview: body_preview(&body),
        status: row.get("status"),
        scenario: row
            .get::<Option<String>, _>("scenario")
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "default".to_owned()),
        template_code: row.get::<Option<String>, _>("template_code"),
        provider: row.get("provider"),
        provider_message_id: row.get("provider_message_id"),
        error_code: row.get("error_code"),
        error_message: row.get("error_message"),
        attempt_count: row.get::<i64, _>("attempt_count"),
        created_at: rfc3339(row.get("created_at")),
        sent_at: row
            .get::<Option<chrono::DateTime<Utc>>, _>("sent_at")
            .map(rfc3339),
        delivered_at: row
            .get::<Option<chrono::DateTime<Utc>>, _>("delivered_at")
            .map(rfc3339),
        failed_at: row
            .get::<Option<chrono::DateTime<Utc>>, _>("failed_at")
            .map(rfc3339),
        payload: row.get::<serde_json::Value, _>("payload_json"),
    }
}

fn rfc3339(value: chrono::DateTime<Utc>) -> String {
    value.to_rfc3339()
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(db_error) if db_error.code().as_deref() == Some("23505"))
}

/// Parses a wire-level resource id into a positive numeric id.
fn parse_scope_id(raw: &str, field: &str) -> Result<i64, StoreError> {
    raw.trim()
        .parse::<i64>()
        .ok()
        .filter(|value| *value > 0)
        .ok_or_else(|| StoreError::Invalid(format!("{field} must be a positive numeric id")))
}

/// Normalizes an optional single-line text field: blank becomes `None`.
fn trim_optional(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|trimmed| !trimmed.is_empty())
        .map(str::to_owned)
}

/// Parses the wire-level optimistic concurrency guard (DATABASE_SPEC §17).
fn parse_expected_version(raw: &str) -> Result<i64, StoreError> {
    raw.trim()
        .parse::<i64>()
        .ok()
        .filter(|value| *value >= 0)
        .ok_or_else(|| {
            StoreError::Invalid("expectedVersion must be a non-negative numeric version".to_owned())
        })
}

/// One stored routing step. `chain_json` accepts both the legacy bare-id array
/// (`["950000000213", …]`, every step enabled) and the current object form
/// (`[{"id":"950000000213","enabled":true}, …]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StoredSendRuleStep {
    id: i64,
    enabled: bool,
}

/// Reads a stored routing chain (`chain_json`) into ordered steps.
fn chain_steps(value: &serde_json::Value) -> Vec<StoredSendRuleStep> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| match item {
                    serde_json::Value::String(raw) => raw
                        .trim()
                        .parse::<i64>()
                        .ok()
                        .map(|id| StoredSendRuleStep { id, enabled: true }),
                    serde_json::Value::Object(map) => {
                        let id = map
                            .get("id")
                            .and_then(|value| value.as_str())
                            .and_then(|raw| raw.trim().parse::<i64>().ok())
                            .or_else(|| map.get("id").and_then(serde_json::Value::as_i64))?;
                        let enabled = map
                            .get("enabled")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(true);
                        Some(StoredSendRuleStep { id, enabled })
                    }
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Orders routing steps by provider delivery priority.
///
/// `sort_by_key` is stable, so steps that share a priority keep their relative
/// order; unknown providers sort last.
fn order_steps(
    steps: &[StoredSendRuleStep],
    priorities: &HashMap<i64, usize>,
) -> Vec<StoredSendRuleStep> {
    let mut ordered = steps.to_vec();
    ordered.sort_by_key(|step| priorities.get(&step.id).copied().unwrap_or(usize::MAX));
    ordered
}

/// Appends a newly initialized identity to an existing chain when missing and
/// re-sorts the result by delivery priority. Returns whether the chain changed;
/// existing step enablement is preserved.
fn extend_chain(
    existing: &[StoredSendRuleStep],
    addition: i64,
    priorities: &HashMap<i64, usize>,
) -> (Vec<StoredSendRuleStep>, bool) {
    if existing.iter().any(|step| step.id == addition) {
        return (existing.to_vec(), false);
    }
    let mut steps = existing.to_vec();
    steps.push(StoredSendRuleStep {
        id: addition,
        enabled: true,
    });
    (order_steps(&steps, priorities), true)
}

/// Serializes routing steps into the current `chain_json` object form.
fn chain_json(steps: &[StoredSendRuleStep]) -> serde_json::Value {
    serde_json::Value::Array(
        steps
            .iter()
            .map(|step| {
                serde_json::json!({
                    "id": step.id.to_string(),
                    "enabled": step.enabled,
                })
            })
            .collect(),
    )
}

#[async_trait::async_trait]
impl MessagingAdminStore for PostgresMessagingAdminStore {
    // ------------------------------------------------------------ notifications

    async fn list_notifications(
        &self,
        subject: &MessagingAdminSubject,
        page: i64,
        page_size: i64,
    ) -> Result<MessagingPage<NotificationItem>, StoreError> {
        let offset = (page - 1) * page_size;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_notification \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let rows = sqlx::query(
            "SELECT n.id, n.title, n.body, n.category, n.priority, n.action_url, n.payload_json, n.created_at, \
                    (SELECT MIN(r.status) FROM messaging_notification_recipient r \
                     WHERE r.notification_id = n.id AND r.tenant_id = n.tenant_id AND r.organization_id = n.organization_id) AS recipient_status, \
                    (SELECT MIN(r.read_at) FROM messaging_notification_recipient r \
                     WHERE r.notification_id = n.id AND r.tenant_id = n.tenant_id AND r.organization_id = n.organization_id) AS read_at \
             FROM messaging_notification n \
             WHERE n.tenant_id = $1 AND n.organization_id = $2 AND n.deleted_at IS NULL \
             ORDER BY n.created_at DESC \
             LIMIT $3 OFFSET $4",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let items = rows
            .into_iter()
            .map(|row| NotificationItem {
                id: row.get::<i64, _>("id").to_string(),
                title: row.get("title"),
                body: row.get("body"),
                category: row.get("category"),
                priority: row.get("priority"),
                status: row
                    .get::<Option<String>, _>("recipient_status")
                    .unwrap_or_else(|| "unread".to_owned()),
                action_url: row.get("action_url"),
                metadata: row.get("payload_json"),
                created_at: rfc3339(row.get("created_at")),
                read_at: row
                    .get::<Option<chrono::DateTime<Utc>>, _>("read_at")
                    .map(rfc3339),
            })
            .collect();

        Ok(MessagingPage {
            items,
            page,
            page_size,
            total_items: total,
        })
    }

    async fn create_notification(
        &self,
        subject: &MessagingAdminSubject,
        command: &CreateNotificationCommand,
        idempotency_key: &str,
    ) -> Result<NotificationItem, StoreError> {
        if command.recipient_user_ids.is_empty() {
            return Err(StoreError::Invalid(
                "recipientUserIds must not be empty".to_owned(),
            ));
        }
        let id = self.next_id();
        let notification_uuid = uuid();
        let payload_json = command
            .metadata
            .clone()
            .unwrap_or_else(|| serde_json::json!({}));
        let result = sqlx::query(
            "INSERT INTO messaging_notification \
             (id, uuid, tenant_id, organization_id, notification_key, category, priority, title, body, action_url, payload_json, idempotency_key, payload_hash, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
        )
        .bind(id)
        .bind(&notification_uuid)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(format!("ntf-{notification_uuid}"))
        .bind(command.category.clone().unwrap_or_else(|| "general".to_owned()))
        .bind(command.priority.clone().unwrap_or_else(|| "normal".to_owned()))
        .bind(&command.title)
        .bind(&command.body)
        .bind(&command.action_url)
        .bind(&payload_json)
        .bind(idempotency_key)
        .bind(sha256_hash(command.body.as_bytes()))
        .bind(subject.operator_id)
        .execute(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("notification with this idempotency key already exists".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;
        if result.rows_affected() == 0 {
            return Err(StoreError::Unavailable(
                "notification insert returned no rows".to_owned(),
            ));
        }

        for user_id in &command.recipient_user_ids {
            sqlx::query(
                "INSERT INTO messaging_notification_recipient \
                 (id, uuid, tenant_id, organization_id, notification_id, recipient_user_id, recipient_type, status) \
                 VALUES ($1, $2, $3, $4, $5, $6, 'user', 'unread')",
            )
            .bind(self.next_id())
            .bind(uuid())
            .bind(subject.tenant_id)
            .bind(subject.organization_id)
            .bind(id)
            .bind(user_id)
            .execute(&self.pool)
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        }

        Ok(NotificationItem {
            id: id.to_string(),
            title: command.title.clone(),
            body: command.body.clone(),
            category: command
                .category
                .clone()
                .unwrap_or_else(|| "general".to_owned()),
            priority: command
                .priority
                .clone()
                .unwrap_or_else(|| "normal".to_owned()),
            status: "unread".to_owned(),
            action_url: command.action_url.clone(),
            metadata: payload_json,
            created_at: rfc3339(Utc::now()),
            read_at: None,
        })
    }

    // ------------------------------------------------------------ announcements

    async fn list_announcements(
        &self,
        subject: &MessagingAdminSubject,
        page: i64,
        page_size: i64,
    ) -> Result<MessagingPage<AnnouncementItem>, StoreError> {
        let offset = (page - 1) * page_size;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_announcement \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let rows = sqlx::query(
            "SELECT id, title, body, severity, status, require_ack, publish_at, expire_at, payload_json, created_at, \
                    (SELECT MIN(r.acknowledged_at) FROM messaging_announcement_receipt r \
                     WHERE r.announcement_id = messaging_announcement.id AND r.tenant_id = messaging_announcement.tenant_id AND r.organization_id = messaging_announcement.organization_id) AS acknowledged_at \
             FROM messaging_announcement \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
             ORDER BY created_at DESC \
             LIMIT $3 OFFSET $4",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let items = rows
            .into_iter()
            .map(|row| AnnouncementItem {
                id: row.get::<i64, _>("id").to_string(),
                title: row.get("title"),
                body: row.get("body"),
                severity: row.get("severity"),
                status: row.get("status"),
                require_ack: row.get("require_ack"),
                publish_at: row
                    .get::<Option<chrono::DateTime<Utc>>, _>("publish_at")
                    .map(rfc3339),
                expire_at: row
                    .get::<Option<chrono::DateTime<Utc>>, _>("expire_at")
                    .map(rfc3339),
                acknowledged_at: row
                    .get::<Option<chrono::DateTime<Utc>>, _>("acknowledged_at")
                    .map(rfc3339),
                metadata: row.get("payload_json"),
                created_at: rfc3339(row.get("created_at")),
            })
            .collect();

        Ok(MessagingPage {
            items,
            page,
            page_size,
            total_items: total,
        })
    }

    async fn publish_announcement(
        &self,
        subject: &MessagingAdminSubject,
        command: &PublishAnnouncementCommand,
        idempotency_key: &str,
    ) -> Result<AnnouncementItem, StoreError> {
        if command.audiences.is_empty() {
            return Err(StoreError::Invalid(
                "audiences must not be empty".to_owned(),
            ));
        }
        let id = self.next_id();
        let announcement_uuid = uuid();
        let publish_at = command
            .publish_at
            .as_deref()
            .map(chrono::DateTime::parse_from_rfc3339)
            .transpose()
            .map_err(|error| {
                StoreError::Invalid(format!("publishAt is not a valid date-time: {error}"))
            })?
            .map(|value| value.with_timezone(&Utc));
        let expire_at = command
            .expire_at
            .as_deref()
            .map(chrono::DateTime::parse_from_rfc3339)
            .transpose()
            .map_err(|error| {
                StoreError::Invalid(format!("expireAt is not a valid date-time: {error}"))
            })?
            .map(|value| value.with_timezone(&Utc));
        if let (Some(publish_at), Some(expire_at)) = (&publish_at, &expire_at) {
            if expire_at <= publish_at {
                return Err(StoreError::Invalid(
                    "expireAt must be after publishAt".to_owned(),
                ));
            }
        }
        let now = Utc::now();
        let status = match &publish_at {
            Some(publish_at) if *publish_at > now => "scheduled",
            _ => "published",
        };
        let payload_json = command
            .metadata
            .clone()
            .unwrap_or_else(|| serde_json::json!({}));

        let result = sqlx::query(
            "INSERT INTO messaging_announcement \
             (id, uuid, tenant_id, organization_id, announcement_key, title, body, severity, status, publish_at, expire_at, require_ack, payload_json, idempotency_key, payload_hash, created_by, published_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)",
        )
        .bind(id)
        .bind(&announcement_uuid)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(format!("ann-{announcement_uuid}"))
        .bind(&command.title)
        .bind(&command.body)
        .bind(command.severity.clone().unwrap_or_else(|| "info".to_owned()))
        .bind(status)
        .bind(publish_at)
        .bind(expire_at)
        .bind(command.require_ack.unwrap_or(false))
        .bind(&payload_json)
        .bind(idempotency_key)
        .bind(sha256_hash(command.body.as_bytes()))
        .bind(subject.operator_id)
        .bind(subject.operator_id)
        .execute(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("announcement with this idempotency key already exists".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;
        if result.rows_affected() == 0 {
            return Err(StoreError::Unavailable(
                "announcement insert returned no rows".to_owned(),
            ));
        }

        for audience in &command.audiences {
            sqlx::query(
                "INSERT INTO messaging_announcement_audience \
                 (id, uuid, tenant_id, organization_id, announcement_id, audience_kind, audience_value) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(self.next_id())
            .bind(uuid())
            .bind(subject.tenant_id)
            .bind(subject.organization_id)
            .bind(id)
            .bind(&audience.kind)
            .bind(audience.value.clone().unwrap_or_else(|| "*".to_owned()))
            .execute(&self.pool)
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        }

        Ok(AnnouncementItem {
            id: id.to_string(),
            title: command.title.clone(),
            body: command.body.clone(),
            severity: command
                .severity
                .clone()
                .unwrap_or_else(|| "info".to_owned()),
            status: status.to_owned(),
            require_ack: command.require_ack.unwrap_or(false),
            publish_at: publish_at.map(rfc3339),
            expire_at: expire_at.map(rfc3339),
            acknowledged_at: None,
            metadata: payload_json,
            created_at: rfc3339(now),
        })
    }

    // ------------------------------------------------------------ push messages

    async fn list_push_messages(
        &self,
        subject: &MessagingAdminSubject,
        page: i64,
        page_size: i64,
    ) -> Result<MessagingPage<PushMessageItem>, StoreError> {
        let offset = (page - 1) * page_size;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_push_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let rows = sqlx::query(
            "SELECT id, title, body, status, badge, collapse_key, data_json, scheduled_at, created_at \
             FROM messaging_push_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
             ORDER BY created_at DESC \
             LIMIT $3 OFFSET $4",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let items = rows
            .into_iter()
            .map(|row| PushMessageItem {
                id: row.get::<i64, _>("id").to_string(),
                title: row.get("title"),
                body: row.get("body"),
                status: row.get("status"),
                badge: row.get("badge"),
                collapse_key: row.get("collapse_key"),
                data: row.get("data_json"),
                scheduled_at: row
                    .get::<Option<chrono::DateTime<Utc>>, _>("scheduled_at")
                    .map(rfc3339),
                created_at: rfc3339(row.get("created_at")),
            })
            .collect();

        Ok(MessagingPage {
            items,
            page,
            page_size,
            total_items: total,
        })
    }

    async fn send_push_message(
        &self,
        subject: &MessagingAdminSubject,
        command: &SendPushMessageCommand,
        idempotency_key: &str,
    ) -> Result<PushMessageItem, StoreError> {
        if command.recipient_user_ids.is_empty() {
            return Err(StoreError::Invalid(
                "recipientUserIds must not be empty".to_owned(),
            ));
        }
        if command.badge.is_some_and(|badge| badge < 0) {
            return Err(StoreError::Invalid("badge must not be negative".to_owned()));
        }
        let id = self.next_id();
        let push_uuid = uuid();
        let data_json = command
            .data
            .clone()
            .unwrap_or_else(|| serde_json::json!({}));
        let scheduled_at = command
            .scheduled_at
            .as_deref()
            .map(chrono::DateTime::parse_from_rfc3339)
            .transpose()
            .map_err(|error| {
                StoreError::Invalid(format!("scheduledAt is not a valid date-time: {error}"))
            })?
            .map(|value| value.with_timezone(&Utc));

        let result = sqlx::query(
            "INSERT INTO messaging_push_message \
             (id, uuid, tenant_id, organization_id, push_key, title, body, badge, collapse_key, data_json, idempotency_key, payload_hash, status, scheduled_at, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'accepted', $13, $14)",
        )
        .bind(id)
        .bind(&push_uuid)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(format!("push-{push_uuid}"))
        .bind(&command.title)
        .bind(&command.body)
        .bind(command.badge)
        .bind(&command.collapse_key)
        .bind(&data_json)
        .bind(idempotency_key)
        .bind(sha256_hash(command.body.as_bytes()))
        .bind(scheduled_at)
        .bind(subject.operator_id)
        .execute(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("push message with this idempotency key already exists".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;
        if result.rows_affected() == 0 {
            return Err(StoreError::Unavailable(
                "push message insert returned no rows".to_owned(),
            ));
        }

        Ok(PushMessageItem {
            id: id.to_string(),
            title: command.title.clone(),
            body: command.body.clone(),
            status: "accepted".to_owned(),
            badge: command.badge,
            collapse_key: command.collapse_key.clone(),
            data: data_json,
            scheduled_at: scheduled_at.map(rfc3339),
            created_at: rfc3339(Utc::now()),
        })
    }

    // -------------------------------------------------------- outbound messages

    async fn list_outbound_messages(
        &self,
        subject: &MessagingAdminSubject,
        page: i64,
        page_size: i64,
    ) -> Result<MessagingPage<OutboundMessageItem>, StoreError> {
        let offset = (page - 1) * page_size;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_outbound_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let rows = sqlx::query(
            "SELECT id, channel, target_masked, subject, body, status, created_at \
             FROM messaging_outbound_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
             ORDER BY created_at DESC \
             LIMIT $3 OFFSET $4",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let items = rows
            .into_iter()
            .map(|row| OutboundMessageItem {
                id: row.get::<i64, _>("id").to_string(),
                channel: row.get("channel"),
                target_masked: row.get("target_masked"),
                subject: row.get("subject"),
                body: row.get("body"),
                status: row.get("status"),
                created_at: rfc3339(row.get("created_at")),
            })
            .collect();

        Ok(MessagingPage {
            items,
            page,
            page_size,
            total_items: total,
        })
    }

    async fn send_outbound_message(
        &self,
        subject: &MessagingAdminSubject,
        command: &SendOutboundMessageCommand,
        idempotency_key: &str,
    ) -> Result<OutboundMessageItem, StoreError> {
        let channel = crate::ports::parse_channel(&command.channel).map_err(StoreError::Invalid)?;
        if command.target.trim().is_empty() {
            return Err(StoreError::Invalid("target must not be empty".to_owned()));
        }
        let provider = command
            .provider
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if let Some(provider) = provider {
            crate::ports::parse_template_channel_provider(channel, provider)
                .map_err(StoreError::Invalid)?;
        }
        if let Some(scenario) = command
            .scenario
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            if scenario.chars().count() > 64 {
                return Err(StoreError::Invalid(
                    "scenario must be at most 64 characters".to_owned(),
                ));
            }
        }
        if let Some(template_code) = command
            .template_code
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            if template_code.chars().count() > 160 {
                return Err(StoreError::Invalid(
                    "templateCode must be at most 160 characters".to_owned(),
                ));
            }
        }
        let id = self.next_id();
        let message_uuid = uuid();
        let mut resolved_body = command.body.clone();
        let mut resolved_subject = command.subject.clone();
        let mut payload_json = command
            .payload
            .clone()
            .unwrap_or_else(|| serde_json::json!({}));
        if !payload_json.is_object() {
            payload_json = serde_json::json!({});
        }
        if let Some(scenario) = command
            .scenario
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            payload_json["scenario"] = serde_json::Value::String(scenario.to_owned());
        }
        if let Some(template_code) = command
            .template_code
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            payload_json["templateCode"] = serde_json::Value::String(template_code.to_owned());
            if resolved_body.trim().is_empty() || resolved_subject.is_none() {
                // Body/subject fill from the template row only. The
                // provider-specific binding is resolved during dispatch
                // (after the record exists) so a missing binding fails
                // the delivery attempt instead of rejecting the send
                // before any record is written.
                let template_row = sqlx::query(
                    "SELECT content, subject FROM messaging_template \
                     WHERE tenant_id = $1 AND organization_id = $2 \
                       AND channel = $3 AND template_code = $4 \
                       AND deleted_at IS NULL \
                     ORDER BY id LIMIT 1",
                )
                .bind(subject.tenant_id)
                .bind(subject.organization_id)
                .bind(channel)
                .bind(template_code)
                .fetch_optional(&self.pool)
                .await
                .map_err(|error| StoreError::Unavailable(error.to_string()))?;
                match template_row {
                    Some(row) => {
                        if resolved_body.trim().is_empty() {
                            resolved_body = row.get(0);
                        }
                        if resolved_subject.is_none() {
                            resolved_subject = row.get(1);
                        }
                    }
                    None if resolved_body.trim().is_empty() => {
                        return Err(StoreError::Invalid(format!(
                            "template `{template_code}` not found for channel `{channel}`"
                        )));
                    }
                    None => {}
                }
            }
            if let Some(provider) = provider {
                payload_json["provider"] = serde_json::Value::String(provider.to_owned());
            }
        } else if let Some(provider) = provider {
            payload_json["provider"] = serde_json::Value::String(provider.to_owned());
        }
        // Recipient recorded for later redispatch (admin-only surfaces;
        // the list/detail views already expose the masked target).
        payload_json["target"] = serde_json::Value::String(command.target.trim().to_owned());
        let target_hash = sha256_hash(command.target.trim().as_bytes());
        let target_masked = mask_target(command.target.trim());

        let result = sqlx::query(
            "INSERT INTO messaging_outbound_message \
             (id, uuid, tenant_id, organization_id, message_key, channel, target_hash, target_masked, subject, body, payload_json, idempotency_key, payload_hash, status, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, 'queued', $14)",
        )
        .bind(id)
        .bind(&message_uuid)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(format!("out-{message_uuid}"))
        .bind(channel)
        .bind(&target_hash)
        .bind(&target_masked)
        .bind(&resolved_subject)
        .bind(&resolved_body)
        .bind(&payload_json)
        .bind(idempotency_key)
        .bind(sha256_hash(resolved_body.as_bytes()))
        .bind(subject.operator_id)
        .execute(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("outbound message with this idempotency key already exists".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;
        if result.rows_affected() == 0 {
            return Err(StoreError::Unavailable(
                "outbound message insert returned no rows".to_owned(),
            ));
        }

        // Record-first delivery: the outbound message above is already
        // durable in the `queued` (sending) state. Write its first
        // delivery attempt row now, then call the provider; only an
        // attempted dispatch may move the record out of `queued`.
        let delivery_id = self.next_id();
        let recorded_provider = payload_json
            .get("provider")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        let delivery_result = sqlx::query(
            "INSERT INTO messaging_outbound_delivery \
             (id, uuid, tenant_id, organization_id, outbound_message_id, channel, provider, status) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, 'queued')",
        )
        .bind(delivery_id)
        .bind(uuid())
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(id)
        .bind(channel)
        .bind(recorded_provider.as_deref())
        .execute(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if delivery_result.rows_affected() == 0 {
            return Err(StoreError::Unavailable(
                "outbound delivery insert returned no rows".to_owned(),
            ));
        }

        let mut final_status = "queued".to_owned();
        let dispatch_outcome = if channel == "sms" {
            self.dispatch_sms_provider(subject, command, &resolved_body, &payload_json)
                .await
        } else if channel == "email" {
            self.dispatch_email_provider(
                subject,
                command,
                resolved_subject.as_deref(),
                &resolved_body,
            )
            .await
        } else {
            None
        };
        if dispatch_outcome.is_some() {
            if let Some(outcome) = dispatch_outcome {
                final_status = outcome.status.to_owned();
                let finished_at = Utc::now();
                sqlx::query(
                    "UPDATE messaging_outbound_delivery \
                     SET provider = $2, provider_message_id = $3, status = $4, \
                         error_code = $5, error_message = $6, \
                         sent_at = CASE WHEN $4 = 'sent' THEN $7 ELSE sent_at END, \
                         failed_at = CASE WHEN $4 = 'failed' THEN $7 ELSE failed_at END, \
                         updated_at = $7 \
                     WHERE id = $1",
                )
                .bind(delivery_id)
                .bind(outcome.provider.as_str())
                .bind(outcome.provider_message_id.as_deref())
                .bind(outcome.status)
                .bind(outcome.error_code.as_deref())
                .bind(outcome.error_message.as_deref())
                .bind(finished_at)
                .execute(&self.pool)
                .await
                .map_err(|error| StoreError::Unavailable(error.to_string()))?;
                sqlx::query(
                    "UPDATE messaging_outbound_message \
                     SET status = $2, updated_at = $3 WHERE id = $1",
                )
                .bind(id)
                .bind(outcome.status)
                .bind(finished_at)
                .execute(&self.pool)
                .await
                .map_err(|error| StoreError::Unavailable(error.to_string()))?;
            }
        }

        Ok(OutboundMessageItem {
            id: id.to_string(),
            channel: channel.to_owned(),
            target_masked,
            subject: resolved_subject,
            body: resolved_body,
            status: final_status,
            created_at: rfc3339(Utc::now()),
        })
    }

    async fn redispatch_send_record(
        &self,
        subject: &MessagingAdminSubject,
        channel: &str,
        record_id: i64,
    ) -> Result<OutboundMessageItem, StoreError> {
        let channel = crate::ports::parse_channel(channel).map_err(StoreError::Invalid)?;
        let row = sqlx::query(
            "SELECT subject, body, payload_json, target_masked, created_at \
             FROM messaging_outbound_message \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 \
               AND channel = $4 AND deleted_at IS NULL",
        )
        .bind(record_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(channel)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| StoreError::NotFound("send record not found".to_owned()))?;

        let stored_subject: Option<String> = row.get(0);
        let stored_body: String = row.get(1);
        let payload_json: serde_json::Value = row.get(2);
        let target_masked: String = row.get(3);
        let created_at: String = rfc3339(row.get(4));

        let target = payload_json
            .get("target")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                StoreError::Invalid(
                    "send record has no recorded recipient; issue a new message instead".to_owned(),
                )
            })?
            .to_owned();

        // Verification records may only be redispatched while the linked
        // code is still pending and fresh; otherwise the redispatch would
        // deliver a stale code whose challenge can no longer verify.
        if let Some(challenge_id) = payload_json
            .get("challengeId")
            .and_then(serde_json::Value::as_str)
        {
            let challenge = sqlx::query(
                "SELECT status, expires_at FROM messaging_verification_challenge \
                 WHERE uuid = $1 AND tenant_id = $2 AND organization_id = $3",
            )
            .bind(challenge_id)
            .bind(subject.tenant_id)
            .bind(subject.organization_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
            let redispatchable = challenge.is_some_and(|row| {
                let status: String = row.get(0);
                let expires_at: chrono::DateTime<Utc> = row.get(1);
                status == "pending" && expires_at > Utc::now()
            });
            if !redispatchable {
                return Err(StoreError::Conflict(
                    "verification code for this record is no longer pending; \
                     issue a new code instead"
                        .to_owned(),
                ));
            }
        }

        let command = SendOutboundMessageCommand {
            channel: channel.to_owned(),
            target: target.clone(),
            subject: stored_subject.clone(),
            body: stored_body.clone(),
            payload: Some(payload_json.clone()),
            scenario: payload_json
                .get("scenario")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
            template_code: payload_json
                .get("templateCode")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
            provider: payload_json
                .get("provider")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
        };

        let delivery_id = self.next_id();
        let delivery_result = sqlx::query(
            "INSERT INTO messaging_outbound_delivery \
             (id, uuid, tenant_id, organization_id, outbound_message_id, channel, provider, status) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, 'queued')",
        )
        .bind(delivery_id)
        .bind(uuid())
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(record_id)
        .bind(channel)
        .bind(command.provider.as_deref())
        .execute(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if delivery_result.rows_affected() == 0 {
            return Err(StoreError::Unavailable(
                "outbound delivery insert returned no rows".to_owned(),
            ));
        }

        let mut final_status = "queued".to_owned();
        let dispatch_outcome = if channel == "sms" {
            self.dispatch_sms_provider(subject, &command, &stored_body, &payload_json)
                .await
        } else {
            self.dispatch_email_provider(subject, &command, stored_subject.as_deref(), &stored_body)
                .await
        };
        if let Some(outcome) = dispatch_outcome {
            final_status = outcome.status.to_owned();
            let finished_at = Utc::now();
            sqlx::query(
                "UPDATE messaging_outbound_delivery \
                 SET provider = $2, provider_message_id = $3, status = $4, \
                     error_code = $5, error_message = $6, \
                     sent_at = CASE WHEN $4 = 'sent' THEN $7 ELSE sent_at END, \
                     failed_at = CASE WHEN $4 = 'failed' THEN $7 ELSE failed_at END, \
                     updated_at = $7 \
                 WHERE id = $1",
            )
            .bind(delivery_id)
            .bind(outcome.provider.as_str())
            .bind(outcome.provider_message_id.as_deref())
            .bind(outcome.status)
            .bind(outcome.error_code.as_deref())
            .bind(outcome.error_message.as_deref())
            .bind(finished_at)
            .execute(&self.pool)
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
            sqlx::query(
                "UPDATE messaging_outbound_message \
                 SET status = $2, updated_at = $3 WHERE id = $1",
            )
            .bind(record_id)
            .bind(outcome.status)
            .bind(finished_at)
            .execute(&self.pool)
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        }

        Ok(OutboundMessageItem {
            id: record_id.to_string(),
            channel: channel.to_owned(),
            target_masked,
            subject: stored_subject,
            body: stored_body,
            status: final_status,
            created_at,
        })
    }

    // ------------------------------------------------------------ send records

    async fn list_send_records(
        &self,
        subject: &MessagingAdminSubject,
        channel: &str,
        filter: &SendRecordFilter,
    ) -> Result<MessagingPage<MessagingSendRecordItem>, StoreError> {
        let channel = crate::ports::parse_channel(channel).map_err(StoreError::Invalid)?;
        if let Some(status) = filter.status.as_deref() {
            crate::ports::parse_outbound_status(status).map_err(StoreError::Invalid)?;
        }
        if let Some(q) = filter.q.as_deref() {
            if q.chars().count() > 128 {
                return Err(StoreError::Invalid(
                    "q must be at most 128 characters".to_owned(),
                ));
            }
        }
        let keyword_pattern = filter
            .q
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{}%", escape_like_pattern(value)));
        let offset = (filter.page - 1) * filter.page_size;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_outbound_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND channel = $3 AND deleted_at IS NULL \
               AND ($4::text IS NULL OR status = $4) \
               AND ($5::timestamptz IS NULL OR created_at >= $5) \
               AND ($6::timestamptz IS NULL OR created_at < $6) \
               AND ($7::text IS NULL OR target_masked ILIKE $7 OR COALESCE(subject, '') ILIKE $7 \
                    OR body ILIKE $7)",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(channel)
        .bind(filter.status.as_deref())
        .bind(filter.from)
        .bind(filter.to)
        .bind(keyword_pattern.as_deref())
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let rows = sqlx::query(
            "SELECT m.id, m.channel, m.target_masked, m.subject, LEFT(m.body, 2000) AS body, m.status, m.payload_json, \
                    COALESCE(NULLIF(m.payload_json->>'scenario', ''), 'default') AS scenario, \
                    NULLIF(m.payload_json->>'templateCode', '') AS template_code, \
                    d.provider, d.provider_message_id, d.error_code, d.error_message, \
                    d.sent_at, d.delivered_at, d.failed_at, \
                    COALESCE(a.attempt_count, 0)::bigint AS attempt_count, m.created_at \
             FROM messaging_outbound_message m \
             LEFT JOIN LATERAL ( \
                SELECT dd.provider, dd.provider_message_id, dd.error_code, dd.error_message, \
                       dd.sent_at, dd.delivered_at, dd.failed_at \
                FROM messaging_outbound_delivery dd \
                WHERE dd.outbound_message_id = m.id AND dd.tenant_id = m.tenant_id \
                  AND dd.organization_id = m.organization_id \
                ORDER BY dd.created_at DESC, dd.id DESC LIMIT 1 \
             ) d ON TRUE \
             LEFT JOIN LATERAL ( \
                SELECT COUNT(1)::bigint AS attempt_count \
                FROM messaging_outbound_delivery da \
                WHERE da.outbound_message_id = m.id AND da.tenant_id = m.tenant_id \
                  AND da.organization_id = m.organization_id \
             ) a ON TRUE \
             WHERE m.tenant_id = $1 AND m.organization_id = $2 AND m.channel = $3 \
               AND m.deleted_at IS NULL \
               AND ($4::text IS NULL OR m.status = $4) \
               AND ($5::timestamptz IS NULL OR m.created_at >= $5) \
               AND ($6::timestamptz IS NULL OR m.created_at < $6) \
               AND ($7::text IS NULL OR m.target_masked ILIKE $7 \
                    OR COALESCE(m.subject, '') ILIKE $7 OR m.body ILIKE $7) \
             ORDER BY m.created_at DESC, m.id DESC \
             LIMIT $8 OFFSET $9",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(channel)
        .bind(filter.status.as_deref())
        .bind(filter.from)
        .bind(filter.to)
        .bind(keyword_pattern.as_deref())
        .bind(filter.page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let items = rows
            .iter()
            .map(send_record_item_from_row)
            .collect::<Vec<_>>();
        Ok(MessagingPage {
            items,
            page: filter.page,
            page_size: filter.page_size,
            total_items: total,
        })
    }

    async fn retrieve_send_record(
        &self,
        subject: &MessagingAdminSubject,
        channel: &str,
        record_id: i64,
    ) -> Result<MessagingSendRecordDetail, StoreError> {
        let channel = crate::ports::parse_channel(channel).map_err(StoreError::Invalid)?;
        let row = sqlx::query(
            "SELECT m.id, m.channel, m.target_masked, m.subject, m.body, m.status, m.payload_json, \
                    COALESCE(NULLIF(m.payload_json->>'scenario', ''), 'default') AS scenario, \
                    NULLIF(m.payload_json->>'templateCode', '') AS template_code, \
                    d.provider, d.provider_message_id, d.error_code, d.error_message, \
                    d.sent_at, d.delivered_at, d.failed_at, \
                    COALESCE(a.attempt_count, 0)::bigint AS attempt_count, m.created_at \
             FROM messaging_outbound_message m \
             LEFT JOIN LATERAL ( \
                SELECT dd.provider, dd.provider_message_id, dd.error_code, dd.error_message, \
                       dd.sent_at, dd.delivered_at, dd.failed_at \
                FROM messaging_outbound_delivery dd \
                WHERE dd.outbound_message_id = m.id AND dd.tenant_id = m.tenant_id \
                  AND dd.organization_id = m.organization_id \
                ORDER BY dd.created_at DESC, dd.id DESC LIMIT 1 \
             ) d ON TRUE \
             LEFT JOIN LATERAL ( \
                SELECT COUNT(1)::bigint AS attempt_count \
                FROM messaging_outbound_delivery da \
                WHERE da.outbound_message_id = m.id AND da.tenant_id = m.tenant_id \
                  AND da.organization_id = m.organization_id \
             ) a ON TRUE \
             WHERE m.id = $1 AND m.tenant_id = $2 AND m.organization_id = $3 \
               AND m.channel = $4 AND m.deleted_at IS NULL",
        )
        .bind(record_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(channel)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| StoreError::NotFound("send record not found".to_owned()))?;

        let attempt_rows = sqlx::query(
            "SELECT id, provider, provider_message_id, status, error_code, error_message, \
                    sent_at, delivered_at, failed_at, created_at \
             FROM messaging_outbound_delivery \
             WHERE outbound_message_id = $1 AND tenant_id = $2 AND organization_id = $3 \
             ORDER BY created_at ASC, id ASC",
        )
        .bind(record_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let attempts = attempt_rows
            .iter()
            .map(|row| MessagingSendAttemptItem {
                id: row.get::<i64, _>("id").to_string(),
                provider: row.get("provider"),
                provider_message_id: row.get("provider_message_id"),
                status: row.get("status"),
                error_code: row.get("error_code"),
                error_message: row.get("error_message"),
                sent_at: row
                    .get::<Option<chrono::DateTime<Utc>>, _>("sent_at")
                    .map(rfc3339),
                delivered_at: row
                    .get::<Option<chrono::DateTime<Utc>>, _>("delivered_at")
                    .map(rfc3339),
                failed_at: row
                    .get::<Option<chrono::DateTime<Utc>>, _>("failed_at")
                    .map(rfc3339),
                created_at: rfc3339(row.get("created_at")),
            })
            .collect();

        Ok(MessagingSendRecordDetail {
            item: send_record_item_from_row(&row),
            attempts,
        })
    }

    async fn notification_dashboard(
        &self,
        subject: &MessagingAdminSubject,
        range_days: i64,
        now: chrono::DateTime<Utc>,
    ) -> Result<MessagingDashboardSummary, StoreError> {
        let range_days = range_days.clamp(1, 365);
        let to = now;
        // The window and the trend must agree: both start at the beginning of
        // the first UTC day, otherwise the first day's totals would exclude the
        // hours before "now" while the trend bucket includes them.
        let from_day: NaiveDate = (now - Duration::days(range_days - 1)).date_naive();
        let from = chrono::DateTime::<Utc>::from_naive_utc_and_offset(
            from_day.and_hms_opt(0, 0, 0).ok_or_else(|| {
                StoreError::Unavailable("dashboard window start is out of range".to_owned())
            })?,
            Utc,
        );
        let to_day: NaiveDate = to.date_naive();

        let totals_row = sqlx::query(
            "SELECT COUNT(1)::bigint AS total, \
                    COUNT(1) FILTER (WHERE channel = 'email')::bigint AS email, \
                    COUNT(1) FILTER (WHERE channel = 'sms')::bigint AS sms, \
                    COUNT(1) FILTER (WHERE status IN ('delivered', 'opened'))::bigint AS delivered, \
                    COUNT(1) FILTER (WHERE status = 'failed')::bigint AS failed, \
                    COUNT(1) FILTER (WHERE status IN ('accepted', 'queued', 'sent'))::bigint AS pending \
             FROM messaging_outbound_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
               AND created_at >= $3 AND created_at <= $4",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(from)
        .bind(to)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let total: i64 = totals_row.get("total");
        let delivered: i64 = totals_row.get("delivered");
        let failed: i64 = totals_row.get("failed");
        let completed = delivered + failed;
        let success_rate = if completed > 0 {
            delivered as f64 / completed as f64
        } else {
            0.0
        };

        let channel_rows = sqlx::query(
            "SELECT channel, COUNT(1)::bigint AS total, \
                    COUNT(1) FILTER (WHERE status IN ('delivered', 'opened'))::bigint AS delivered, \
                    COUNT(1) FILTER (WHERE status = 'failed')::bigint AS failed, \
                    COUNT(1) FILTER (WHERE status IN ('accepted', 'queued', 'sent'))::bigint AS pending \
             FROM messaging_outbound_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
               AND created_at >= $3 AND created_at <= $4 \
             GROUP BY channel ORDER BY channel",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let by_channel = channel_rows
            .iter()
            .map(|row| MessagingDashboardChannel {
                channel: row.get("channel"),
                total: row.get("total"),
                delivered: row.get("delivered"),
                failed: row.get("failed"),
                pending: row.get("pending"),
            })
            .collect();

        let status_rows = sqlx::query(
            "SELECT status, COUNT(1)::bigint AS count \
             FROM messaging_outbound_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
               AND created_at >= $3 AND created_at <= $4 \
             GROUP BY status ORDER BY count DESC",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let by_status = status_rows
            .iter()
            .map(|row| MessagingDashboardStatus {
                status: row.get("status"),
                count: row.get("count"),
            })
            .collect();

        let scenario_rows = sqlx::query(
            "SELECT COALESCE(NULLIF(payload_json->>'scenario', ''), 'default') AS scenario, \
                    channel, COUNT(1)::bigint AS total, \
                    COUNT(1) FILTER (WHERE status = 'failed')::bigint AS failed \
             FROM messaging_outbound_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
               AND created_at >= $3 AND created_at <= $4 \
             GROUP BY scenario, channel ORDER BY total DESC LIMIT 10",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let by_scenario = scenario_rows
            .iter()
            .map(|row| MessagingDashboardScenario {
                scenario: row.get("scenario"),
                channel: row.get("channel"),
                total: row.get("total"),
                failed: row.get("failed"),
            })
            .collect();

        let provider_rows = sqlx::query(
            "SELECT COALESCE(d.provider, 'unknown') AS provider, m.channel, \
                    COUNT(1)::bigint AS total, \
                    COUNT(1) FILTER (WHERE m.status = 'failed')::bigint AS failed \
             FROM messaging_outbound_message m \
             LEFT JOIN LATERAL ( \
                SELECT dd.provider FROM messaging_outbound_delivery dd \
                WHERE dd.outbound_message_id = m.id AND dd.tenant_id = m.tenant_id \
                  AND dd.organization_id = m.organization_id \
                ORDER BY dd.created_at DESC, dd.id DESC LIMIT 1 \
             ) d ON TRUE \
             WHERE m.tenant_id = $1 AND m.organization_id = $2 AND m.deleted_at IS NULL \
               AND m.created_at >= $3 AND m.created_at <= $4 \
             GROUP BY provider, m.channel ORDER BY total DESC LIMIT 10",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let by_provider = provider_rows
            .iter()
            .map(|row| MessagingDashboardProvider {
                provider: row.get("provider"),
                channel: row.get("channel"),
                total: row.get("total"),
                failed: row.get("failed"),
            })
            .collect();

        let trend_rows = sqlx::query(
            "SELECT to_char(date_trunc('day', created_at), 'YYYY-MM-DD') AS day, \
                    COUNT(1) FILTER (WHERE channel = 'email')::bigint AS email, \
                    COUNT(1) FILTER (WHERE channel = 'sms')::bigint AS sms, \
                    COUNT(1) FILTER (WHERE status IN ('delivered', 'opened'))::bigint AS delivered, \
                    COUNT(1) FILTER (WHERE status = 'failed')::bigint AS failed \
             FROM messaging_outbound_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
               AND created_at >= $3 AND created_at <= $4 \
             GROUP BY day ORDER BY day",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let mut trend_by_day: HashMap<String, (i64, i64, i64, i64)> = HashMap::new();
        for row in &trend_rows {
            trend_by_day.insert(
                row.get("day"),
                (
                    row.get("email"),
                    row.get("sms"),
                    row.get("delivered"),
                    row.get("failed"),
                ),
            );
        }
        let mut trend = Vec::with_capacity(range_days as usize);
        let mut day = from_day;
        while day <= to_day {
            let key = day.format("%Y-%m-%d").to_string();
            let (email, sms, delivered, failed) = trend_by_day.remove(&key).unwrap_or((0, 0, 0, 0));
            trend.push(MessagingDashboardTrendPoint {
                date: key,
                email,
                sms,
                delivered,
                failed,
            });
            day += Duration::days(1);
        }

        let failure_filter = SendRecordFilter {
            status: Some("failed".to_owned()),
            q: None,
            from: Some(from),
            to: Some(to),
            page: 1,
            page_size: 5,
        };
        let mut recent_failures = Vec::new();
        for channel in ["email", "sms"] {
            let page = self
                .list_send_records(subject, channel, &failure_filter)
                .await?;
            recent_failures.extend(page.items);
        }
        recent_failures.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        recent_failures.truncate(5);

        Ok(MessagingDashboardSummary {
            range_days,
            from: rfc3339(from),
            to: rfc3339(to),
            totals: MessagingDashboardTotals {
                total,
                email: totals_row.get("email"),
                sms: totals_row.get("sms"),
                delivered,
                failed,
                pending: totals_row.get("pending"),
                success_rate,
            },
            by_channel,
            by_status,
            by_scenario,
            by_provider,
            trend,
            recent_failures,
        })
    }

    // ----------------------------------------------------- verification policies

    async fn list_verification_policies(
        &self,
        subject: &MessagingAdminSubject,
        page: i64,
        page_size: i64,
    ) -> Result<MessagingPage<VerificationPolicyItem>, StoreError> {
        let offset = (page - 1) * page_size;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_verification_policy \
             WHERE tenant_id = $1 AND organization_id = $2",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let rows = sqlx::query(
            "SELECT id, scene_code, channel, ttl_seconds, max_attempts, message_subject, message_body_pattern, enabled, version \
             FROM messaging_verification_policy \
             WHERE tenant_id = $1 AND organization_id = $2 \
             ORDER BY created_at DESC \
             LIMIT $3 OFFSET $4",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let items = rows
            .into_iter()
            .map(|row| VerificationPolicyItem {
                id: row.get::<i64, _>("id").to_string(),
                scene_code: row.get("scene_code"),
                channel: row.get("channel"),
                ttl_seconds: row.get("ttl_seconds"),
                max_attempts: row.get("max_attempts"),
                message_subject: row.get("message_subject"),
                message_body_pattern: row.get("message_body_pattern"),
                enabled: row.get("enabled"),
                version: row.get::<i64, _>("version").to_string(),
            })
            .collect();

        Ok(MessagingPage {
            items,
            page,
            page_size,
            total_items: total,
        })
    }

    async fn update_verification_policy(
        &self,
        subject: &MessagingAdminSubject,
        policy_id: i64,
        command: &UpdateVerificationPolicyCommand,
        _idempotency_key: &str,
    ) -> Result<VerificationPolicyItem, StoreError> {
        if let Some(ttl) = command.ttl_seconds {
            if ttl <= 0 {
                return Err(StoreError::Invalid(
                    "ttlSeconds must be positive".to_owned(),
                ));
            }
        }
        if let Some(attempts) = command.max_attempts {
            if attempts <= 0 {
                return Err(StoreError::Invalid(
                    "maxAttempts must be positive".to_owned(),
                ));
            }
        }
        if let Some(pattern) = &command.message_body_pattern {
            if pattern.trim().is_empty() {
                return Err(StoreError::Invalid(
                    "messageBodyPattern must not be empty".to_owned(),
                ));
            }
        }
        let row = sqlx::query(
            "UPDATE messaging_verification_policy SET \
                ttl_seconds = COALESCE($3, ttl_seconds), \
                max_attempts = COALESCE($4, max_attempts), \
                message_subject = $5, \
                message_body_pattern = COALESCE($6, message_body_pattern), \
                enabled = COALESCE($7, enabled), \
                updated_by = $8, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $9 \
               AND version = $10 \
             RETURNING id, scene_code, channel, ttl_seconds, max_attempts, message_subject, message_body_pattern, enabled, version",
        )
        .bind(policy_id)
        .bind(subject.tenant_id)
        .bind(command.ttl_seconds)
        .bind(command.max_attempts)
        .bind(&command.message_subject)
        .bind(&command.message_body_pattern)
        .bind(command.enabled)
        .bind(subject.operator_id)
        .bind(subject.organization_id)
        .bind(parse_expected_version(&command.expected_version)?)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let row = match row {
            Some(row) => row,
            None => {
                return Err(self
                    .version_conflict_or_missing(
                        "messaging_verification_policy",
                        policy_id,
                        subject,
                        "verification policy",
                    )
                    .await);
            }
        };

        Ok(VerificationPolicyItem {
            id: row.get::<i64, _>("id").to_string(),
            scene_code: row.get("scene_code"),
            channel: row.get("channel"),
            ttl_seconds: row.get("ttl_seconds"),
            max_attempts: row.get("max_attempts"),
            message_subject: row.get("message_subject"),
            message_body_pattern: row.get("message_body_pattern"),
            enabled: row.get("enabled"),
            version: row.get::<i64, _>("version").to_string(),
        })
    }

    // ---------------------------------------------------------- email accounts

    async fn list_email_accounts(
        &self,
        subject: &MessagingAdminSubject,
        page: i64,
        page_size: i64,
    ) -> Result<MessagingPage<EmailAccountItem>, StoreError> {
        let offset = (page - 1) * page_size;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_email_account \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let rows = sqlx::query(
            "SELECT id, name, provider, config_json, secret_ciphertext, secret_key_id, secret_fingerprint, enabled, receive_enabled, created_at, updated_at, version, version \
             FROM messaging_email_account \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
             ORDER BY updated_at DESC, id DESC \
             LIMIT $3 OFFSET $4",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let mut items = Vec::with_capacity(rows.len());
        for row in rows {
            items.push(self.email_account_item(subject, row).await?);
        }
        self.hydrate_email_account_bindings(subject, &mut items)
            .await?;
        Ok(MessagingPage {
            items,
            page,
            page_size,
            total_items: total,
        })
    }

    async fn create_email_account(
        &self,
        subject: &MessagingAdminSubject,
        command: &CreateEmailAccountCommand,
        _idempotency_key: &str,
    ) -> Result<EmailAccountItem, StoreError> {
        let name = command.name.trim();
        if name.is_empty() {
            return Err(StoreError::Invalid("name must not be empty".to_owned()));
        }
        if name.chars().count() > 128 {
            return Err(StoreError::Invalid(
                "name must be at most 128 characters".to_owned(),
            ));
        }
        let provider =
            crate::ports::parse_email_provider(&command.provider).map_err(StoreError::Invalid)?;
        let encoded = self.encode_channel_secret(subject, "email", command.secret.as_ref())?;
        let provider_account_id =
            crate::ports::parse_provider_account_id(command.provider_account_id.as_deref())
                .map_err(StoreError::Invalid)?;

        let row = sqlx::query(
            "INSERT INTO messaging_email_account \
             (id, uuid, tenant_id, organization_id, name, provider, config_json, secret_ciphertext, secret_key_id, secret_fingerprint, enabled, receive_enabled, created_by, provider_account_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
             RETURNING id, name, provider, config_json, secret_ciphertext, secret_key_id, secret_fingerprint, enabled, receive_enabled, created_at, updated_at, version",
        )
        .bind(self.next_id())
        .bind(uuid())
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(name)
        .bind(provider)
        .bind(&command.config)
        .bind(encoded.as_ref().map(|value| value.ciphertext.as_str()))
        .bind(encoded.as_ref().map(|value| value.key_id.as_str()))
        .bind(encoded.as_ref().map(|value| value.fingerprint.as_str()))
        .bind(command.enabled)
        .bind(command.receive_enabled)
        .bind(subject.operator_id)
        .bind(provider_account_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("email account name already exists".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;

        let mut item = self.email_account_item(subject, row).await?;
        self.hydrate_email_account_bindings(subject, std::slice::from_mut(&mut item))
            .await?;
        if encoded.is_some() {
            item.has_secret = true;
            item.key_display_masked = mask_secret(command.secret.as_deref().unwrap_or(""));
        }
        Ok(item)
    }

    async fn retrieve_email_account(
        &self,
        subject: &MessagingAdminSubject,
        account_id: i64,
    ) -> Result<EmailAccountItem, StoreError> {
        let row = sqlx::query(
            "SELECT id, name, provider, config_json, secret_ciphertext, secret_key_id, secret_fingerprint, enabled, receive_enabled, created_at, updated_at, version, version \
             FROM messaging_email_account \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| StoreError::NotFound("email account not found".to_owned()))?;
        let mut item = self.email_account_item(subject, row).await?;
        self.hydrate_email_account_bindings(subject, std::slice::from_mut(&mut item))
            .await?;
        Ok(item)
    }

    async fn update_email_account(
        &self,
        subject: &MessagingAdminSubject,
        account_id: i64,
        command: &UpdateEmailAccountCommand,
        _idempotency_key: &str,
    ) -> Result<EmailAccountItem, StoreError> {
        let name = command.name.trim();
        if name.is_empty() {
            return Err(StoreError::Invalid("name must not be empty".to_owned()));
        }
        if name.chars().count() > 128 {
            return Err(StoreError::Invalid(
                "name must be at most 128 characters".to_owned(),
            ));
        }
        let provider =
            crate::ports::parse_email_provider(&command.provider).map_err(StoreError::Invalid)?;
        let encoded = self.encode_channel_secret(subject, "email", command.secret.as_ref())?;
        // `None` keeps the existing binding; `Some("")` clears it so the account
        // falls back to its own stored credential.
        let bind_provider_account = command.provider_account_id.is_some();
        let provider_account_id =
            crate::ports::parse_provider_account_id(command.provider_account_id.as_deref())
                .map_err(StoreError::Invalid)?;

        let row = sqlx::query(
            "UPDATE messaging_email_account SET \
                name = $4, \
                provider = $5, \
                config_json = $6, \
                enabled = $7, \
                receive_enabled = $8, \
                secret_ciphertext = COALESCE($9, secret_ciphertext), \
                secret_key_id = COALESCE($10, secret_key_id), \
                secret_fingerprint = COALESCE($11, secret_fingerprint), \
                updated_by = $12, \
                provider_account_id = CASE WHEN $14 THEN $15 ELSE provider_account_id END, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL \
               AND version = $13 \
             RETURNING id, name, provider, config_json, secret_ciphertext, secret_key_id, secret_fingerprint, enabled, receive_enabled, created_at, updated_at, version, version",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(name)
        .bind(provider)
        .bind(&command.config)
        .bind(command.enabled)
        .bind(command.receive_enabled)
        .bind(encoded.as_ref().map(|value| value.ciphertext.as_str()))
        .bind(encoded.as_ref().map(|value| value.key_id.as_str()))
        .bind(encoded.as_ref().map(|value| value.fingerprint.as_str()))
        .bind(subject.operator_id)
        .bind(parse_expected_version(&command.expected_version)?)
        .bind(bind_provider_account)
        .bind(provider_account_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("email account name already exists".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;
        let row = match row {
            Some(row) => row,
            None => {
                return Err(self
                    .version_conflict_or_missing(
                        "messaging_email_account",
                        account_id,
                        subject,
                        "email account",
                    )
                    .await);
            }
        };

        let mut item = self.email_account_item(subject, row).await?;
        self.hydrate_email_account_bindings(subject, std::slice::from_mut(&mut item))
            .await?;
        if encoded.is_some() {
            item.has_secret = true;
            item.key_display_masked = mask_secret(command.secret.as_deref().unwrap_or(""));
        }
        Ok(item)
    }

    async fn delete_email_account(
        &self,
        subject: &MessagingAdminSubject,
        account_id: i64,
        _idempotency_key: &str,
    ) -> Result<(), StoreError> {
        // Reference check + account soft delete + sender cascade run in one
        // transaction (DATABASE_SPEC §17): a partial failure must not leave a
        // deleted account with live senders.
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let referenced: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_email_send_rule r \
             WHERE r.tenant_id = $1 AND r.organization_id = $2 AND r.deleted_at IS NULL \
               AND EXISTS ( \
                   SELECT 1 FROM messaging_email_sender s \
                   WHERE s.account_id = $3 AND s.tenant_id = $1 AND s.organization_id = $2 \
                     AND s.deleted_at IS NULL \
                     AND (r.chain_json @> to_jsonb(s.id::text) \
                          OR r.chain_json @> jsonb_build_array(jsonb_build_object('id', s.id::text))) \
               )",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(account_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if referenced > 0 {
            return Err(StoreError::Conflict(
                "email account is referenced by a send rule; remove it from the rule chains first"
                    .to_owned(),
            ));
        }

        let result = sqlx::query(
            "UPDATE messaging_email_account SET \
                deleted_at = CURRENT_TIMESTAMP, \
                deleted_by = $4, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(subject.operator_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if result.rows_affected() == 0 {
            return Err(StoreError::NotFound("email account not found".to_owned()));
        }

        sqlx::query(
            "UPDATE messaging_email_sender SET \
                deleted_at = CURRENT_TIMESTAMP, \
                deleted_by = $4, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE account_id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(subject.operator_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        tx.commit()
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        Ok(())
    }

    async fn initialize_email_provider(
        &self,
        subject: &MessagingAdminSubject,
        provider: &str,
    ) -> Result<ProviderInitialization, StoreError> {
        let preset = email_provider_default(provider)
            .ok_or_else(|| StoreError::Invalid(format!("unknown email provider `{provider}`")))?;
        let config = preset_config(preset.config_json);

        // One transaction: account + sender + rules converge together or not at
        // all (DATABASE_SPEC §17), and `FOR UPDATE` keeps a concurrent initialize
        // or operator edit from producing a partial chain.
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let existing_account: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM messaging_email_account \
             WHERE tenant_id = $1 AND organization_id = $2 AND provider = $3 \
               AND deleted_at IS NULL \
             ORDER BY id LIMIT 1 \
             FOR UPDATE",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(preset.provider)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let (account_id, created_account) = match existing_account {
            Some(account_id) => {
                // Merge only missing keys: `preset || existing` keeps every
                // operator-provided value and adds the defaults they have not
                // set yet. An unchanged config performs no write.
                sqlx::query(
                    "UPDATE messaging_email_account SET \
                        config_json = $4 || config_json, \
                        updated_at = CURRENT_TIMESTAMP, \
                        version = version + 1 \
                     WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 \
                       AND deleted_at IS NULL \
                       AND config_json <> ($4 || config_json)",
                )
                .bind(account_id)
                .bind(subject.tenant_id)
                .bind(subject.organization_id)
                .bind(&config)
                .execute(&mut *tx)
                .await
                .map_err(|error| StoreError::Unavailable(error.to_string()))?;
                (account_id, false)
            }
            None => {
                let account_id = self.next_id();
                sqlx::query(
                    "INSERT INTO messaging_email_account \
                     (id, uuid, tenant_id, organization_id, name, provider, config_json, \
                      enabled, receive_enabled, created_by) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
                )
                .bind(account_id)
                .bind(uuid())
                .bind(subject.tenant_id)
                .bind(subject.organization_id)
                .bind(preset.name)
                .bind(preset.provider)
                .bind(&config)
                .bind(preset.enabled)
                .bind(preset.receive_enabled)
                .bind(subject.operator_id)
                .execute(&mut *tx)
                .await
                .map_err(|error| {
                    if is_unique_violation(&error) {
                        StoreError::Conflict(
                            "email account was created concurrently; retry initialize".to_owned(),
                        )
                    } else {
                        StoreError::Unavailable(error.to_string())
                    }
                })?;
                (account_id, true)
            }
        };

        let existing_sender: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM messaging_email_sender \
             WHERE tenant_id = $1 AND organization_id = $2 AND account_id = $3 \
               AND deleted_at IS NULL \
             ORDER BY id LIMIT 1 \
             FOR UPDATE",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(account_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let identity_id = match existing_sender {
            Some(sender_id) => sender_id,
            None => {
                let sender_id = self.next_id();
                sqlx::query(
                    "INSERT INTO messaging_email_sender \
                     (id, uuid, tenant_id, organization_id, account_id, from_address, \
                      from_name, enabled, created_by) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
                )
                .bind(sender_id)
                .bind(uuid())
                .bind(subject.tenant_id)
                .bind(subject.organization_id)
                .bind(account_id)
                .bind(preset.from_address)
                .bind(preset.from_name)
                .bind(preset.enabled)
                .bind(subject.operator_id)
                .execute(&mut *tx)
                .await
                .map_err(|error| {
                    if is_unique_violation(&error) {
                        StoreError::Conflict(
                            "email sender was created concurrently; retry initialize".to_owned(),
                        )
                    } else {
                        StoreError::Unavailable(error.to_string())
                    }
                })?;
                sender_id
            }
        };

        // Priority map for every sender of this scope, so a chain created from
        // scratch — or an appended step — keeps the canonical default-first
        // order regardless of the click order.
        let sender_rows = sqlx::query(
            "SELECT s.id, a.provider FROM messaging_email_sender s \
             JOIN messaging_email_account a ON a.id = s.account_id \
             WHERE s.tenant_id = $1 AND s.organization_id = $2 \
               AND s.deleted_at IS NULL AND a.deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let mut priorities: HashMap<i64, usize> = HashMap::with_capacity(sender_rows.len());
        let mut all_sender_ids: Vec<i64> = Vec::with_capacity(sender_rows.len());
        for row in sender_rows {
            let sender_id: i64 = row.get("id");
            let sender_provider: String = row.get("provider");
            priorities.insert(sender_id, email_provider_priority(&sender_provider));
            all_sender_ids.push(sender_id);
        }
        let canonical_chain: Vec<StoredSendRuleStep> = order_steps(
            &all_sender_ids
                .iter()
                .map(|id| StoredSendRuleStep {
                    id: *id,
                    enabled: true,
                })
                .collect::<Vec<_>>(),
            &priorities,
        );

        let rule_rows = sqlx::query(
            "SELECT id, scenario, chain_json FROM messaging_email_send_rule \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
             FOR UPDATE",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let mut rules: HashMap<String, (i64, serde_json::Value)> =
            HashMap::with_capacity(rule_rows.len());
        for row in rule_rows {
            rules.insert(row.get("scenario"), (row.get("id"), row.get("chain_json")));
        }

        let mut rules_ensured = 0usize;
        for scenario in SEND_RULE_SCENARIOS {
            match rules.get(*scenario) {
                Some((rule_id, stored_chain)) => {
                    let existing_steps = chain_steps(stored_chain);
                    let (next_steps, changed) =
                        extend_chain(&existing_steps, identity_id, &priorities);
                    if changed {
                        sqlx::query(
                            "UPDATE messaging_email_send_rule SET \
                                chain_json = $4, \
                                updated_at = CURRENT_TIMESTAMP, \
                                version = version + 1 \
                             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3",
                        )
                        .bind(rule_id)
                        .bind(subject.tenant_id)
                        .bind(subject.organization_id)
                        .bind(chain_json(&next_steps))
                        .execute(&mut *tx)
                        .await
                        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
                    }
                }
                None => {
                    sqlx::query(
                        "INSERT INTO messaging_email_send_rule \
                         (id, uuid, tenant_id, organization_id, scenario, chain_json, \
                          enabled, created_by) \
                         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                    )
                    .bind(self.next_id())
                    .bind(uuid())
                    .bind(subject.tenant_id)
                    .bind(subject.organization_id)
                    .bind(*scenario)
                    .bind(chain_json(&canonical_chain))
                    .bind(true)
                    .bind(subject.operator_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|error| {
                        if is_unique_violation(&error) {
                            StoreError::Conflict(
                                "email send rule was created concurrently; retry initialize"
                                    .to_owned(),
                            )
                        } else {
                            StoreError::Unavailable(error.to_string())
                        }
                    })?;
                }
            }
            rules_ensured += 1;
        }

        tx.commit()
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        Ok(ProviderInitialization {
            account_id,
            identity_id,
            rules_ensured,
            created_account,
        })
    }

    // ----------------------------------------------------------- email senders

    async fn list_email_senders(
        &self,
        subject: &MessagingAdminSubject,
        account_id: Option<i64>,
        page: i64,
        page_size: i64,
    ) -> Result<MessagingPage<EmailSenderItem>, StoreError> {
        let offset = (page - 1) * page_size;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_email_sender \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
               AND ($3::bigint IS NULL OR account_id = $3)",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(account_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let rows = sqlx::query(
            "SELECT s.id, s.account_id, a.name AS account_name, s.from_address, s.from_name, s.enabled, s.version, s.created_at, s.updated_at \
             FROM messaging_email_sender s \
             JOIN messaging_email_account a ON a.id = s.account_id \
             WHERE s.tenant_id = $1 AND s.organization_id = $2 AND s.deleted_at IS NULL \
               AND ($3::bigint IS NULL OR s.account_id = $3) \
             ORDER BY s.updated_at DESC, s.id DESC \
             LIMIT $4 OFFSET $5",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(account_id)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let items = rows
            .into_iter()
            .map(email_sender_item_from_row)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        Ok(MessagingPage {
            items,
            page,
            page_size,
            total_items: total,
        })
    }

    async fn create_email_sender(
        &self,
        subject: &MessagingAdminSubject,
        command: &CreateEmailSenderCommand,
        _idempotency_key: &str,
    ) -> Result<EmailSenderItem, StoreError> {
        let account_id = parse_scope_id(&command.account_id, "accountId")?;
        let from_address = command.from_address.trim();
        if let Err(error) = crate::ports::parse_email_address(from_address) {
            return Err(StoreError::Invalid(error));
        }
        sqlx::query(
            "SELECT id FROM messaging_email_account \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| StoreError::NotFound("email account not found".to_owned()))?;

        let row = sqlx::query(
            "INSERT INTO messaging_email_sender \
             (id, uuid, tenant_id, organization_id, account_id, from_address, from_name, enabled, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
             RETURNING id",
        )
        .bind(self.next_id())
        .bind(uuid())
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(account_id)
        .bind(from_address)
        .bind(trim_optional(&command.from_name))
        .bind(command.enabled)
        .bind(subject.operator_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("sender address already exists for this email account".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;
        self.load_email_sender(subject, row.get::<i64, _>("id"))
            .await
    }

    async fn retrieve_email_sender(
        &self,
        subject: &MessagingAdminSubject,
        sender_id: i64,
    ) -> Result<EmailSenderItem, StoreError> {
        self.load_email_sender(subject, sender_id).await
    }

    async fn update_email_sender(
        &self,
        subject: &MessagingAdminSubject,
        sender_id: i64,
        command: &UpdateEmailSenderCommand,
        _idempotency_key: &str,
    ) -> Result<EmailSenderItem, StoreError> {
        let from_address = command.from_address.trim();
        if let Err(error) = crate::ports::parse_email_address(from_address) {
            return Err(StoreError::Invalid(error));
        }
        let updated = sqlx::query(
            "UPDATE messaging_email_sender SET \
                from_address = $4, \
                from_name = $5, \
                enabled = $6, \
                updated_by = $7, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL \
               AND version = $8 \
             RETURNING id",
        )
        .bind(sender_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(from_address)
        .bind(trim_optional(&command.from_name))
        .bind(command.enabled)
        .bind(subject.operator_id)
        .bind(parse_expected_version(&command.expected_version)?)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict(
                    "sender address already exists for this email account".to_owned(),
                )
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;
        let updated = match updated {
            Some(updated) => updated,
            None => {
                return Err(self
                    .version_conflict_or_missing(
                        "messaging_email_sender",
                        sender_id,
                        subject,
                        "email sender",
                    )
                    .await);
            }
        };
        self.load_email_sender(subject, updated.get::<i64, _>("id"))
            .await
    }

    async fn delete_email_sender(
        &self,
        subject: &MessagingAdminSubject,
        sender_id: i64,
        _idempotency_key: &str,
    ) -> Result<(), StoreError> {
        let referenced: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_email_send_rule \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
               AND (chain_json @> to_jsonb($3::text) \
                    OR chain_json @> jsonb_build_array(jsonb_build_object('id', $3::text)))",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(sender_id.to_string())
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if referenced > 0 {
            return Err(StoreError::Conflict(
                "email sender is referenced by a send rule; remove it from the rule chains first"
                    .to_owned(),
            ));
        }

        let result = sqlx::query(
            "UPDATE messaging_email_sender SET \
                deleted_at = CURRENT_TIMESTAMP, \
                deleted_by = $4, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(sender_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(subject.operator_id)
        .execute(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if result.rows_affected() == 0 {
            return Err(StoreError::NotFound("email sender not found".to_owned()));
        }
        Ok(())
    }

    // ---------------------------------------------------------- email send rules

    async fn list_email_send_rules(
        &self,
        subject: &MessagingAdminSubject,
    ) -> Result<Vec<EmailSendRuleItem>, StoreError> {
        let rows = sqlx::query(
            "SELECT scenario, chain_json, enabled, updated_at, version FROM messaging_email_send_rule \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let mut by_scenario: HashMap<
            String,
            (Vec<StoredSendRuleStep>, bool, Option<String>, String),
        > = HashMap::new();
        for row in rows {
            let scenario: String = row.get("scenario");
            let chain_value: serde_json::Value = row.get("chain_json");
            by_scenario.insert(
                scenario,
                (
                    chain_steps(&chain_value),
                    row.get("enabled"),
                    Some(rfc3339(row.get("updated_at"))),
                    row.get::<i64, _>("version").to_string(),
                ),
            );
        }

        let mut items = Vec::with_capacity(SEND_RULE_SCENARIOS.len());
        for scenario in SEND_RULE_SCENARIOS {
            let (steps, enabled, updated_at, version) = by_scenario
                .remove(*scenario)
                .unwrap_or_else(|| (Vec::new(), true, None, "0".to_owned()));
            let chain = self.resolve_email_chain(subject, &steps).await?;
            items.push(EmailSendRuleItem {
                scenario: (*scenario).to_owned(),
                chain,
                enabled,
                updated_at,
                version,
            });
        }
        Ok(items)
    }

    async fn update_email_send_rule(
        &self,
        subject: &MessagingAdminSubject,
        scenario: &str,
        command: &UpdateEmailSendRuleCommand,
        _idempotency_key: &str,
    ) -> Result<EmailSendRuleItem, StoreError> {
        let scenario =
            crate::ports::parse_send_rule_scenario(scenario).map_err(StoreError::Invalid)?;
        let mut steps: Vec<StoredSendRuleStep> = Vec::with_capacity(command.steps.len());
        for raw in &command.steps {
            let id = parse_scope_id(&raw.sender_id, "senderId")?;
            if steps.iter().any(|step| step.id == id) {
                return Err(StoreError::Invalid(format!(
                    "send rule chain contains duplicate sender `{}`",
                    raw.sender_id
                )));
            }
            steps.push(StoredSendRuleStep {
                id,
                enabled: raw.enabled,
            });
        }
        if command.enabled && !steps.iter().any(|step| step.enabled) {
            return Err(StoreError::Invalid(
                "an enabled send rule requires at least one enabled step".to_owned(),
            ));
        }
        if !steps.is_empty() {
            let ids: Vec<i64> = steps.iter().map(|step| step.id).collect();
            let known: i64 = sqlx::query_scalar(
                "SELECT COUNT(DISTINCT id) FROM messaging_email_sender \
                 WHERE tenant_id = $1 AND organization_id = $2 AND id = ANY($3) AND deleted_at IS NULL",
            )
            .bind(subject.tenant_id)
            .bind(subject.organization_id)
            .bind(&ids)
            .fetch_one(&self.pool)
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
            if known != steps.len() as i64 {
                return Err(StoreError::Invalid(
                    "send rule chain references an unknown email sender".to_owned(),
                ));
            }
        }

        let chain_json = chain_json(&steps);

        let row = sqlx::query(
            "INSERT INTO messaging_email_send_rule \
             (id, uuid, tenant_id, organization_id, scenario, chain_json, enabled, created_by, updated_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
             ON CONFLICT (tenant_id, organization_id, scenario) WHERE deleted_at IS NULL DO UPDATE SET \
                chain_json = EXCLUDED.chain_json, \
                enabled = EXCLUDED.enabled, \
                updated_by = EXCLUDED.updated_by, \
                updated_at = CURRENT_TIMESTAMP, \
                version = messaging_email_send_rule.version + 1 \
             WHERE messaging_email_send_rule.version = $10 \
             RETURNING id, scenario, chain_json, enabled, updated_at, version",
        )
        .bind(self.next_id())
        .bind(uuid())
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(scenario)
        .bind(&chain_json)
        .bind(command.enabled)
        .bind(subject.operator_id)
        .bind(subject.operator_id)
        .bind(parse_expected_version(&command.expected_version)?)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let row = row.ok_or_else(|| {
            StoreError::Conflict(
                "email send rule was modified concurrently; reload and retry".to_owned(),
            )
        })?;

        let stored_steps = chain_steps(&row.get::<serde_json::Value, _>("chain_json"));
        let chain = self.resolve_email_chain(subject, &stored_steps).await?;
        Ok(EmailSendRuleItem {
            scenario: row.get("scenario"),
            chain,
            enabled: row.get("enabled"),
            updated_at: Some(rfc3339(row.get("updated_at"))),
            version: row.get::<i64, _>("version").to_string(),
        })
    }

    // -------------------------------------------------------------- sms accounts

    async fn list_sms_accounts(
        &self,
        subject: &MessagingAdminSubject,
        page: i64,
        page_size: i64,
    ) -> Result<MessagingPage<SmsAccountItem>, StoreError> {
        let offset = (page - 1) * page_size;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_sms_account \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let rows = sqlx::query(
            "SELECT id, name, provider, config_json, secret_ciphertext, secret_key_id, secret_fingerprint, enabled, created_at, updated_at, version \
             FROM messaging_sms_account \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
             ORDER BY updated_at DESC, id DESC \
             LIMIT $3 OFFSET $4",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let mut items = Vec::with_capacity(rows.len());
        for row in rows {
            items.push(self.sms_account_item(subject, row).await?);
        }
        self.hydrate_sms_account_bindings(subject, &mut items)
            .await?;
        Ok(MessagingPage {
            items,
            page,
            page_size,
            total_items: total,
        })
    }

    async fn create_sms_account(
        &self,
        subject: &MessagingAdminSubject,
        command: &CreateSmsAccountCommand,
        _idempotency_key: &str,
    ) -> Result<SmsAccountItem, StoreError> {
        let name = command.name.trim();
        if name.is_empty() {
            return Err(StoreError::Invalid("name must not be empty".to_owned()));
        }
        if name.chars().count() > 128 {
            return Err(StoreError::Invalid(
                "name must be at most 128 characters".to_owned(),
            ));
        }
        let provider =
            crate::ports::parse_sms_provider(&command.provider).map_err(StoreError::Invalid)?;
        let encoded = self.encode_channel_secret(subject, "sms", command.secret.as_ref())?;
        let provider_account_id =
            crate::ports::parse_provider_account_id(command.provider_account_id.as_deref())
                .map_err(StoreError::Invalid)?;

        let row = sqlx::query(
            "INSERT INTO messaging_sms_account \
             (id, uuid, tenant_id, organization_id, name, provider, config_json, secret_ciphertext, secret_key_id, secret_fingerprint, enabled, created_by, provider_account_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) \
             RETURNING id, name, provider, config_json, secret_ciphertext, secret_key_id, secret_fingerprint, enabled, created_at, updated_at, version",
        )
        .bind(self.next_id())
        .bind(uuid())
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(name)
        .bind(provider)
        .bind(&command.config)
        .bind(encoded.as_ref().map(|value| value.ciphertext.as_str()))
        .bind(encoded.as_ref().map(|value| value.key_id.as_str()))
        .bind(encoded.as_ref().map(|value| value.fingerprint.as_str()))
        .bind(command.enabled)
        .bind(subject.operator_id)
        .bind(provider_account_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("sms account name already exists".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;

        let mut item = self.sms_account_item(subject, row).await?;
        self.hydrate_sms_account_bindings(subject, std::slice::from_mut(&mut item))
            .await?;
        if encoded.is_some() {
            item.has_secret = true;
            item.key_display_masked = mask_secret(command.secret.as_deref().unwrap_or(""));
        }
        Ok(item)
    }

    async fn retrieve_sms_account(
        &self,
        subject: &MessagingAdminSubject,
        account_id: i64,
    ) -> Result<SmsAccountItem, StoreError> {
        let row = sqlx::query(
            "SELECT id, name, provider, config_json, secret_ciphertext, secret_key_id, secret_fingerprint, enabled, created_at, updated_at, version \
             FROM messaging_sms_account \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| StoreError::NotFound("sms account not found".to_owned()))?;
        let mut item = self.sms_account_item(subject, row).await?;
        self.hydrate_sms_account_bindings(subject, std::slice::from_mut(&mut item))
            .await?;
        Ok(item)
    }

    async fn update_sms_account(
        &self,
        subject: &MessagingAdminSubject,
        account_id: i64,
        command: &UpdateSmsAccountCommand,
        _idempotency_key: &str,
    ) -> Result<SmsAccountItem, StoreError> {
        let name = command.name.trim();
        if name.is_empty() {
            return Err(StoreError::Invalid("name must not be empty".to_owned()));
        }
        if name.chars().count() > 128 {
            return Err(StoreError::Invalid(
                "name must be at most 128 characters".to_owned(),
            ));
        }
        let provider =
            crate::ports::parse_sms_provider(&command.provider).map_err(StoreError::Invalid)?;
        let encoded = self.encode_channel_secret(subject, "sms", command.secret.as_ref())?;
        // `None` keeps the existing binding; `Some("")` clears it.
        let bind_provider_account = command.provider_account_id.is_some();
        let provider_account_id =
            crate::ports::parse_provider_account_id(command.provider_account_id.as_deref())
                .map_err(StoreError::Invalid)?;

        let row = sqlx::query(
            "UPDATE messaging_sms_account SET \
                name = $4, \
                provider = $5, \
                config_json = $6, \
                enabled = $7, \
                secret_ciphertext = COALESCE($8, secret_ciphertext), \
                secret_key_id = COALESCE($9, secret_key_id), \
                secret_fingerprint = COALESCE($10, secret_fingerprint), \
                updated_by = $11, \
                provider_account_id = CASE WHEN $13 THEN $14 ELSE provider_account_id END, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL \
               AND version = $12 \
             RETURNING id, name, provider, config_json, secret_ciphertext, secret_key_id, secret_fingerprint, enabled, created_at, updated_at, version, version",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(name)
        .bind(provider)
        .bind(&command.config)
        .bind(command.enabled)
        .bind(encoded.as_ref().map(|value| value.ciphertext.as_str()))
        .bind(encoded.as_ref().map(|value| value.key_id.as_str()))
        .bind(encoded.as_ref().map(|value| value.fingerprint.as_str()))
        .bind(subject.operator_id)
        .bind(parse_expected_version(&command.expected_version)?)
        .bind(bind_provider_account)
        .bind(provider_account_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("sms account name already exists".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;
        let row = match row {
            Some(row) => row,
            None => {
                return Err(self
                    .version_conflict_or_missing(
                        "messaging_sms_account",
                        account_id,
                        subject,
                        "sms account",
                    )
                    .await);
            }
        };

        let mut item = self.sms_account_item(subject, row).await?;
        self.hydrate_sms_account_bindings(subject, std::slice::from_mut(&mut item))
            .await?;
        if encoded.is_some() {
            item.has_secret = true;
            item.key_display_masked = mask_secret(command.secret.as_deref().unwrap_or(""));
        }
        Ok(item)
    }

    async fn delete_sms_account(
        &self,
        subject: &MessagingAdminSubject,
        account_id: i64,
        _idempotency_key: &str,
    ) -> Result<(), StoreError> {
        // Reference check + account soft delete + signature cascade run in one
        // transaction (DATABASE_SPEC §17): a partial failure must not leave a
        // deleted account with live signatures.
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let referenced: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_sms_send_rule r \
             WHERE r.tenant_id = $1 AND r.organization_id = $2 AND r.deleted_at IS NULL \
               AND EXISTS ( \
                   SELECT 1 FROM messaging_sms_signature s \
                   WHERE s.account_id = $3 AND s.tenant_id = $1 AND s.organization_id = $2 \
                     AND s.deleted_at IS NULL \
                     AND (r.chain_json @> to_jsonb(s.id::text) \
                          OR r.chain_json @> jsonb_build_array(jsonb_build_object('id', s.id::text))) \
               )",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(account_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if referenced > 0 {
            return Err(StoreError::Conflict(
                "sms account is referenced by a send rule; remove it from the rule chains first"
                    .to_owned(),
            ));
        }

        let result = sqlx::query(
            "UPDATE messaging_sms_account SET \
                deleted_at = CURRENT_TIMESTAMP, \
                deleted_by = $4, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(subject.operator_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if result.rows_affected() == 0 {
            return Err(StoreError::NotFound("sms account not found".to_owned()));
        }

        sqlx::query(
            "UPDATE messaging_sms_signature SET \
                deleted_at = CURRENT_TIMESTAMP, \
                deleted_by = $4, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE account_id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(subject.operator_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        tx.commit()
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        Ok(())
    }

    async fn initialize_sms_provider(
        &self,
        subject: &MessagingAdminSubject,
        provider: &str,
    ) -> Result<ProviderInitialization, StoreError> {
        let preset = sms_provider_default(provider)
            .ok_or_else(|| StoreError::Invalid(format!("unknown sms provider `{provider}`")))?;
        let config = preset_config(preset.config_json);

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let existing_account: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM messaging_sms_account \
             WHERE tenant_id = $1 AND organization_id = $2 AND provider = $3 \
               AND deleted_at IS NULL \
             ORDER BY id LIMIT 1 \
             FOR UPDATE",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(preset.provider)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let (account_id, created_account) = match existing_account {
            Some(account_id) => {
                sqlx::query(
                    "UPDATE messaging_sms_account SET \
                        config_json = $4 || config_json, \
                        updated_at = CURRENT_TIMESTAMP, \
                        version = version + 1 \
                     WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 \
                       AND deleted_at IS NULL \
                       AND config_json <> ($4 || config_json)",
                )
                .bind(account_id)
                .bind(subject.tenant_id)
                .bind(subject.organization_id)
                .bind(&config)
                .execute(&mut *tx)
                .await
                .map_err(|error| StoreError::Unavailable(error.to_string()))?;
                (account_id, false)
            }
            None => {
                let account_id = self.next_id();
                sqlx::query(
                    "INSERT INTO messaging_sms_account \
                     (id, uuid, tenant_id, organization_id, name, provider, config_json, \
                      enabled, created_by) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
                )
                .bind(account_id)
                .bind(uuid())
                .bind(subject.tenant_id)
                .bind(subject.organization_id)
                .bind(preset.name)
                .bind(preset.provider)
                .bind(&config)
                .bind(preset.enabled)
                .bind(subject.operator_id)
                .execute(&mut *tx)
                .await
                .map_err(|error| {
                    if is_unique_violation(&error) {
                        StoreError::Conflict(
                            "sms account was created concurrently; retry initialize".to_owned(),
                        )
                    } else {
                        StoreError::Unavailable(error.to_string())
                    }
                })?;
                (account_id, true)
            }
        };

        let existing_signature: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM messaging_sms_signature \
             WHERE tenant_id = $1 AND organization_id = $2 AND account_id = $3 \
               AND deleted_at IS NULL \
             ORDER BY id LIMIT 1 \
             FOR UPDATE",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(account_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let identity_id = match existing_signature {
            Some(signature_id) => signature_id,
            None => {
                let signature_id = self.next_id();
                sqlx::query(
                    "INSERT INTO messaging_sms_signature \
                     (id, uuid, tenant_id, organization_id, account_id, sign_name, \
                      enabled, created_by) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                )
                .bind(signature_id)
                .bind(uuid())
                .bind(subject.tenant_id)
                .bind(subject.organization_id)
                .bind(account_id)
                .bind(preset.sign_name)
                .bind(preset.enabled)
                .bind(subject.operator_id)
                .execute(&mut *tx)
                .await
                .map_err(|error| {
                    if is_unique_violation(&error) {
                        StoreError::Conflict(
                            "sms signature was created concurrently; retry initialize".to_owned(),
                        )
                    } else {
                        StoreError::Unavailable(error.to_string())
                    }
                })?;
                signature_id
            }
        };

        let signature_rows = sqlx::query(
            "SELECT s.id, a.provider FROM messaging_sms_signature s \
             JOIN messaging_sms_account a ON a.id = s.account_id \
             WHERE s.tenant_id = $1 AND s.organization_id = $2 \
               AND s.deleted_at IS NULL AND a.deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let mut priorities: HashMap<i64, usize> = HashMap::with_capacity(signature_rows.len());
        let mut all_signature_ids: Vec<i64> = Vec::with_capacity(signature_rows.len());
        for row in signature_rows {
            let signature_id: i64 = row.get("id");
            let signature_provider: String = row.get("provider");
            priorities.insert(signature_id, sms_provider_priority(&signature_provider));
            all_signature_ids.push(signature_id);
        }
        let canonical_chain: Vec<StoredSendRuleStep> = order_steps(
            &all_signature_ids
                .iter()
                .map(|id| StoredSendRuleStep {
                    id: *id,
                    enabled: true,
                })
                .collect::<Vec<_>>(),
            &priorities,
        );

        let rule_rows = sqlx::query(
            "SELECT id, scenario, chain_json FROM messaging_sms_send_rule \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
             FOR UPDATE",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let mut rules: HashMap<String, (i64, serde_json::Value)> =
            HashMap::with_capacity(rule_rows.len());
        for row in rule_rows {
            rules.insert(row.get("scenario"), (row.get("id"), row.get("chain_json")));
        }

        let mut rules_ensured = 0usize;
        for scenario in SEND_RULE_SCENARIOS {
            match rules.get(*scenario) {
                Some((rule_id, stored_chain)) => {
                    let existing_steps = chain_steps(stored_chain);
                    let (next_steps, changed) =
                        extend_chain(&existing_steps, identity_id, &priorities);
                    if changed {
                        sqlx::query(
                            "UPDATE messaging_sms_send_rule SET \
                                chain_json = $4, \
                                updated_at = CURRENT_TIMESTAMP, \
                                version = version + 1 \
                             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3",
                        )
                        .bind(rule_id)
                        .bind(subject.tenant_id)
                        .bind(subject.organization_id)
                        .bind(chain_json(&next_steps))
                        .execute(&mut *tx)
                        .await
                        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
                    }
                }
                None => {
                    sqlx::query(
                        "INSERT INTO messaging_sms_send_rule \
                         (id, uuid, tenant_id, organization_id, scenario, chain_json, \
                          enabled, created_by) \
                         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                    )
                    .bind(self.next_id())
                    .bind(uuid())
                    .bind(subject.tenant_id)
                    .bind(subject.organization_id)
                    .bind(*scenario)
                    .bind(chain_json(&canonical_chain))
                    .bind(true)
                    .bind(subject.operator_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|error| {
                        if is_unique_violation(&error) {
                            StoreError::Conflict(
                                "sms send rule was created concurrently; retry initialize"
                                    .to_owned(),
                            )
                        } else {
                            StoreError::Unavailable(error.to_string())
                        }
                    })?;
                }
            }
            rules_ensured += 1;
        }

        tx.commit()
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        Ok(ProviderInitialization {
            account_id,
            identity_id,
            rules_ensured,
            created_account,
        })
    }

    // ---------------------------------------------------------- sms signatures

    async fn list_sms_signatures(
        &self,
        subject: &MessagingAdminSubject,
        account_id: Option<i64>,
        page: i64,
        page_size: i64,
    ) -> Result<MessagingPage<SmsSignatureItem>, StoreError> {
        let offset = (page - 1) * page_size;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_sms_signature \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
               AND ($3::bigint IS NULL OR account_id = $3)",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(account_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let rows = sqlx::query(
            "SELECT s.id, s.account_id, a.name AS account_name, s.sign_name, s.enabled, s.version, s.created_at, s.updated_at, \
                    s.provider_account_id, s.is_default, \
                    CASE WHEN s.provider_account_id IS NULL THEN NULL \
                         ELSE messaging_provider_account_ready(s.provider_account_id) \
                    END AS provider_account_ready \
             FROM messaging_sms_signature s \
             JOIN messaging_sms_account a ON a.id = s.account_id \
             WHERE s.tenant_id = $1 AND s.organization_id = $2 AND s.deleted_at IS NULL \
               AND ($3::bigint IS NULL OR s.account_id = $3) \
             ORDER BY s.is_default DESC, s.updated_at DESC, s.id DESC \
             LIMIT $4 OFFSET $5",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(account_id)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let items = rows
            .into_iter()
            .map(sms_signature_item_from_row)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        Ok(MessagingPage {
            items,
            page,
            page_size,
            total_items: total,
        })
    }

    async fn create_sms_signature(
        &self,
        subject: &MessagingAdminSubject,
        command: &CreateSmsSignatureCommand,
        _idempotency_key: &str,
    ) -> Result<SmsSignatureItem, StoreError> {
        let account_id = parse_scope_id(&command.account_id, "accountId")?;
        let sign_name = command.sign_name.trim();
        if let Err(error) = crate::ports::parse_sms_sign_name(sign_name) {
            return Err(StoreError::Invalid(error));
        }
        let provider_account_id =
            crate::ports::parse_provider_account_id(command.provider_account_id.as_deref())
                .map_err(StoreError::Invalid)?;
        sqlx::query(
            "SELECT id FROM messaging_sms_account \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| StoreError::NotFound("sms account not found".to_owned()))?;

        let row = sqlx::query(
            "INSERT INTO messaging_sms_signature \
             (id, uuid, tenant_id, organization_id, account_id, sign_name, enabled, created_by, \
              provider_account_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
             RETURNING id",
        )
        .bind(self.next_id())
        .bind(uuid())
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(account_id)
        .bind(sign_name)
        .bind(command.enabled)
        .bind(subject.operator_id)
        .bind(provider_account_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("signature already exists for this sms account".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;
        self.load_sms_signature(subject, row.get::<i64, _>("id"))
            .await
    }

    async fn retrieve_sms_signature(
        &self,
        subject: &MessagingAdminSubject,
        signature_id: i64,
    ) -> Result<SmsSignatureItem, StoreError> {
        self.load_sms_signature(subject, signature_id).await
    }

    async fn update_sms_signature(
        &self,
        subject: &MessagingAdminSubject,
        signature_id: i64,
        command: &UpdateSmsSignatureCommand,
        _idempotency_key: &str,
    ) -> Result<SmsSignatureItem, StoreError> {
        let sign_name = command.sign_name.trim();
        if let Err(error) = crate::ports::parse_sms_sign_name(sign_name) {
            return Err(StoreError::Invalid(error));
        }
        // `None` leaves the existing binding untouched; `Some("")` clears it and
        // falls the signature back to the account's own stored credential.
        let bind_provider_account = command.provider_account_id.is_some();
        let provider_account_id =
            crate::ports::parse_provider_account_id(command.provider_account_id.as_deref())
                .map_err(StoreError::Invalid)?;
        let updated = sqlx::query(
            "UPDATE messaging_sms_signature SET \
                sign_name = $4, \
                enabled = $5, \
                updated_by = $6, \
                provider_account_id = CASE WHEN $8 THEN $9 ELSE provider_account_id END, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL \
               AND version = $7 \
             RETURNING id",
        )
        .bind(signature_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(sign_name)
        .bind(command.enabled)
        .bind(subject.operator_id)
        .bind(parse_expected_version(&command.expected_version)?)
        .bind(bind_provider_account)
        .bind(provider_account_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("signature already exists for this sms account".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;
        let updated = match updated {
            Some(updated) => updated,
            None => {
                return Err(self
                    .version_conflict_or_missing(
                        "messaging_sms_signature",
                        signature_id,
                        subject,
                        "sms signature",
                    )
                    .await);
            }
        };
        self.load_sms_signature(subject, updated.get::<i64, _>("id"))
            .await
    }

    async fn delete_sms_signature(
        &self,
        subject: &MessagingAdminSubject,
        signature_id: i64,
        _idempotency_key: &str,
    ) -> Result<(), StoreError> {
        let referenced: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_sms_send_rule \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
               AND (chain_json @> to_jsonb($3::text) \
                    OR chain_json @> jsonb_build_array(jsonb_build_object('id', $3::text)))",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(signature_id.to_string())
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if referenced > 0 {
            return Err(StoreError::Conflict(
                "sms signature is referenced by a send rule; remove it from the rule chains first"
                    .to_owned(),
            ));
        }

        let result = sqlx::query(
            "UPDATE messaging_sms_signature SET \
                deleted_at = CURRENT_TIMESTAMP, \
                deleted_by = $4, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(signature_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(subject.operator_id)
        .execute(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if result.rows_affected() == 0 {
            return Err(StoreError::NotFound("sms signature not found".to_owned()));
        }
        Ok(())
    }

    // --------------------------------------------------------- sms send rules

    async fn list_sms_send_rules(
        &self,
        subject: &MessagingAdminSubject,
    ) -> Result<Vec<SmsSendRuleItem>, StoreError> {
        let rows = sqlx::query(
            "SELECT scenario, chain_json, enabled, updated_at, version FROM messaging_sms_send_rule \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let mut by_scenario: HashMap<
            String,
            (Vec<StoredSendRuleStep>, bool, Option<String>, String),
        > = HashMap::new();
        for row in rows {
            let scenario: String = row.get("scenario");
            let chain_value: serde_json::Value = row.get("chain_json");
            by_scenario.insert(
                scenario,
                (
                    chain_steps(&chain_value),
                    row.get("enabled"),
                    Some(rfc3339(row.get("updated_at"))),
                    row.get::<i64, _>("version").to_string(),
                ),
            );
        }

        let mut items = Vec::with_capacity(SEND_RULE_SCENARIOS.len());
        for scenario in SEND_RULE_SCENARIOS {
            let (steps, enabled, updated_at, version) = by_scenario
                .remove(*scenario)
                .unwrap_or_else(|| (Vec::new(), true, None, "0".to_owned()));
            let chain = self.resolve_sms_chain(subject, &steps).await?;
            items.push(SmsSendRuleItem {
                scenario: (*scenario).to_owned(),
                chain,
                enabled,
                updated_at,
                version,
            });
        }
        Ok(items)
    }

    async fn update_sms_send_rule(
        &self,
        subject: &MessagingAdminSubject,
        scenario: &str,
        command: &UpdateSmsSendRuleCommand,
        _idempotency_key: &str,
    ) -> Result<SmsSendRuleItem, StoreError> {
        let scenario =
            crate::ports::parse_send_rule_scenario(scenario).map_err(StoreError::Invalid)?;
        let mut steps: Vec<StoredSendRuleStep> = Vec::with_capacity(command.steps.len());
        for raw in &command.steps {
            let id = parse_scope_id(&raw.signature_id, "signatureId")?;
            if steps.iter().any(|step| step.id == id) {
                return Err(StoreError::Invalid(format!(
                    "send rule chain contains duplicate signature `{}`",
                    raw.signature_id
                )));
            }
            steps.push(StoredSendRuleStep {
                id,
                enabled: raw.enabled,
            });
        }
        if command.enabled && !steps.iter().any(|step| step.enabled) {
            return Err(StoreError::Invalid(
                "an enabled send rule requires at least one enabled step".to_owned(),
            ));
        }
        if !steps.is_empty() {
            let ids: Vec<i64> = steps.iter().map(|step| step.id).collect();
            let known: i64 = sqlx::query_scalar(
                "SELECT COUNT(DISTINCT id) FROM messaging_sms_signature \
                 WHERE tenant_id = $1 AND organization_id = $2 AND id = ANY($3) AND deleted_at IS NULL",
            )
            .bind(subject.tenant_id)
            .bind(subject.organization_id)
            .bind(&ids)
            .fetch_one(&self.pool)
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
            if known != steps.len() as i64 {
                return Err(StoreError::Invalid(
                    "send rule chain references an unknown sms signature".to_owned(),
                ));
            }
        }

        let chain_json = chain_json(&steps);

        let row = sqlx::query(
            "INSERT INTO messaging_sms_send_rule \
             (id, uuid, tenant_id, organization_id, scenario, chain_json, enabled, created_by, updated_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
             ON CONFLICT (tenant_id, organization_id, scenario) WHERE deleted_at IS NULL DO UPDATE SET \
                chain_json = EXCLUDED.chain_json, \
                enabled = EXCLUDED.enabled, \
                updated_by = EXCLUDED.updated_by, \
                updated_at = CURRENT_TIMESTAMP, \
                version = messaging_sms_send_rule.version + 1 \
             WHERE messaging_sms_send_rule.version = $10 \
             RETURNING id, scenario, chain_json, enabled, updated_at, version",
        )
        .bind(self.next_id())
        .bind(uuid())
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(scenario)
        .bind(&chain_json)
        .bind(command.enabled)
        .bind(subject.operator_id)
        .bind(subject.operator_id)
        .bind(parse_expected_version(&command.expected_version)?)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let row = row.ok_or_else(|| {
            StoreError::Conflict(
                "sms send rule was modified concurrently; reload and retry".to_owned(),
            )
        })?;

        let stored_steps = chain_steps(&row.get::<serde_json::Value, _>("chain_json"));
        let chain = self.resolve_sms_chain(subject, &stored_steps).await?;
        Ok(SmsSendRuleItem {
            scenario: row.get("scenario"),
            chain,
            enabled: row.get("enabled"),
            updated_at: Some(rfc3339(row.get("updated_at"))),
            version: row.get::<i64, _>("version").to_string(),
        })
    }

    // --------------------------------------------------------------- templates

    async fn list_templates(
        &self,
        subject: &MessagingAdminSubject,
        channel: Option<&str>,
        status: Option<&str>,
        keyword: Option<&str>,
        page: i64,
        page_size: i64,
    ) -> Result<MessagingPage<TemplateItem>, StoreError> {
        if let Some(channel) = channel {
            crate::ports::parse_channel(channel).map_err(StoreError::Invalid)?;
        }
        if let Some(status) = status {
            crate::ports::parse_template_status(Some(status)).map_err(StoreError::Invalid)?;
        }
        let offset = (page - 1) * page_size;
        let keyword_pattern = keyword.map(|value| format!("%{value}%"));

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_template \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
               AND ($3::text IS NULL OR channel = $3) \
               AND ($4::text IS NULL OR status = $4) \
               AND ($5::text IS NULL OR template_code ILIKE $5 OR name ILIKE $5)",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(channel)
        .bind(status)
        .bind(keyword_pattern.as_deref())
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let rows = sqlx::query(
            "SELECT id, uuid, channel, template_code, name, subject, content, variables_json, approval_status, approval_note, status, version, created_at, updated_at, created_by \
             FROM messaging_template \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
               AND ($3::text IS NULL OR channel = $3) \
               AND ($4::text IS NULL OR status = $4) \
               AND ($5::text IS NULL OR template_code ILIKE $5 OR name ILIKE $5) \
             ORDER BY updated_at DESC \
             LIMIT $6 OFFSET $7",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(channel)
        .bind(status)
        .bind(keyword_pattern.as_deref())
        .bind(page_size)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        let items = rows
            .into_iter()
            .map(template_item_from_row)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;

        Ok(MessagingPage {
            items,
            page,
            page_size,
            total_items: total,
        })
    }

    async fn create_template(
        &self,
        subject: &MessagingAdminSubject,
        command: &CreateTemplateCommand,
        _idempotency_key: &str,
    ) -> Result<TemplateItem, StoreError> {
        crate::ports::parse_channel(&command.channel).map_err(StoreError::Invalid)?;
        if command.template_code.trim().is_empty() {
            return Err(StoreError::Invalid(
                "templateCode must not be empty".to_owned(),
            ));
        }
        if command.name.trim().is_empty() {
            return Err(StoreError::Invalid("name must not be empty".to_owned()));
        }
        if command.content.trim().is_empty() {
            return Err(StoreError::Invalid("content must not be empty".to_owned()));
        }
        if command.channel == "email"
            && command
                .subject
                .as_deref()
                .is_none_or(|value| value.is_empty())
        {
            return Err(StoreError::Invalid(
                "subject is required for email templates".to_owned(),
            ));
        }
        let approval_status = crate::ports::parse_template_approval_status(
            &command.channel,
            command.approval_status.as_deref(),
        )
        .map_err(StoreError::Invalid)?;
        let status = crate::ports::parse_template_status(command.status.as_deref())
            .map_err(StoreError::Invalid)?;
        let variables = command
            .variables
            .clone()
            .unwrap_or_else(|| extract_template_variables(&command.content));

        let id = self.next_id();
        let template_uuid = uuid();
        let row = sqlx::query(
            "INSERT INTO messaging_template \
             (id, uuid, tenant_id, organization_id, channel, template_code, name, subject, content, variables_json, approval_status, approval_note, status, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
             RETURNING id, uuid, channel, template_code, name, subject, content, variables_json, approval_status, approval_note, status, version, created_at, updated_at, created_by",
        )
        .bind(id)
        .bind(&template_uuid)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(&command.channel)
        .bind(&command.template_code)
        .bind(&command.name)
        .bind(&command.subject)
        .bind(&command.content)
        .bind(serde_json::to_value(&variables).unwrap_or_else(|_| serde_json::json!([])))
        .bind(approval_status)
        .bind(&command.approval_note)
        .bind(status)
        .bind(subject.operator_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                StoreError::Conflict("template code already exists for this channel".to_owned())
            } else {
                StoreError::Unavailable(error.to_string())
            }
        })?;

        template_item_from_row(row).map_err(|error| StoreError::Unavailable(error.to_string()))
    }

    async fn retrieve_template(
        &self,
        subject: &MessagingAdminSubject,
        template_id: i64,
    ) -> Result<TemplateItem, StoreError> {
        let row = sqlx::query(
            "SELECT id, uuid, channel, template_code, name, subject, content, variables_json, approval_status, approval_note, status, version, created_at, updated_at, created_by \
             FROM messaging_template \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(template_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| StoreError::NotFound("template not found".to_owned()))?;

        template_item_from_row(row).map_err(|error| StoreError::Unavailable(error.to_string()))
    }

    async fn update_template(
        &self,
        subject: &MessagingAdminSubject,
        template_id: i64,
        command: &UpdateTemplateCommand,
        _idempotency_key: &str,
    ) -> Result<TemplateItem, StoreError> {
        if command.name.trim().is_empty() {
            return Err(StoreError::Invalid("name must not be empty".to_owned()));
        }
        if command.content.trim().is_empty() {
            return Err(StoreError::Invalid("content must not be empty".to_owned()));
        }
        if let Some(approval_status) = &command.approval_status {
            crate::ports::parse_template_approval_status("email", Some(approval_status))
                .map_err(StoreError::Invalid)?;
        }
        let status = crate::ports::parse_template_status(command.status.as_deref())
            .map_err(StoreError::Invalid)?;

        let row = sqlx::query(
            "UPDATE messaging_template SET \
                name = $4, \
                subject = $5, \
                content = $6, \
                variables_json = COALESCE($7, variables_json), \
                approval_status = COALESCE($8, approval_status), \
                approval_note = COALESCE($9, approval_note), \
                status = $10, \
                updated_by = $11, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL \
               AND version = $12 \
             RETURNING id, uuid, channel, template_code, name, subject, content, variables_json, approval_status, approval_note, status, version, created_at, updated_at, created_by",
        )
        .bind(template_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(&command.name)
        .bind(&command.subject)
        .bind(&command.content)
        .bind(
            command
                .variables
                .as_ref()
                .map(|variables| serde_json::to_value(variables).unwrap_or_else(|_| serde_json::json!([]))),
        )
        .bind(&command.approval_status)
        .bind(&command.approval_note)
        .bind(status)
        .bind(subject.operator_id)
        .bind(parse_expected_version(&command.expected_version)?)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let row = match row {
            Some(row) => row,
            None => {
                return Err(self
                    .version_conflict_or_missing(
                        "messaging_template",
                        template_id,
                        subject,
                        "template",
                    )
                    .await);
            }
        };

        template_item_from_row(row).map_err(|error| StoreError::Unavailable(error.to_string()))
    }

    async fn delete_template(
        &self,
        subject: &MessagingAdminSubject,
        template_id: i64,
        _idempotency_key: &str,
    ) -> Result<(), StoreError> {
        let result = sqlx::query(
            "UPDATE messaging_template SET \
                deleted_at = CURRENT_TIMESTAMP, \
                deleted_by = $3, \
                updated_at = CURRENT_TIMESTAMP, \
                version = version + 1 \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(template_id)
        .bind(subject.tenant_id)
        .bind(subject.operator_id)
        .execute(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if result.rows_affected() == 0 {
            return Err(StoreError::NotFound("template not found".to_owned()));
        }
        Ok(())
    }

    async fn list_template_providers(
        &self,
        subject: &MessagingAdminSubject,
        template_id: i64,
    ) -> Result<Vec<TemplateProviderBindingItem>, StoreError> {
        let channel = self.template_channel(subject, template_id).await?;
        let rows = sqlx::query(
            "SELECT provider, provider_template_id, provider_template_name, sync_status, \
                    sync_message, last_synced_at, version \
             FROM messaging_template_provider \
             WHERE tenant_id = $1 AND organization_id = $2 AND template_id = $3",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(template_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let mut items = rows
            .into_iter()
            .map(template_provider_binding_from_row)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        items.sort_by_key(|item| template_provider_priority(&channel, &item.provider));
        Ok(items)
    }

    async fn sync_template_providers(
        &self,
        subject: &MessagingAdminSubject,
        template_id: i64,
        command: &SyncTemplateProvidersCommand,
        _idempotency_key: &str,
    ) -> Result<TemplateProviderSyncResult, StoreError> {
        let (channel, template_code, template_name) =
            self.template_identity(subject, template_id).await?;
        let mut providers: Vec<&'static str> = match command.providers.as_ref() {
            Some(values) => {
                let mut deduped = Vec::new();
                for value in values {
                    let provider = crate::ports::parse_template_channel_provider(&channel, value)
                        .map_err(StoreError::Invalid)?;
                    if !deduped.contains(&provider) {
                        deduped.push(provider);
                    }
                }
                deduped
            }
            None => template_providers_for_channel(&channel),
        };
        if providers.is_empty() {
            return Err(StoreError::Invalid(
                "at least one provider is required".to_owned(),
            ));
        }
        providers.sort_by_key(|provider| template_provider_priority(&channel, provider));
        let overwrite = command.overwrite.unwrap_or(false);
        for provider in providers {
            let provider_template_id = if channel == "email" {
                Some(format!("{provider}:{template_code}"))
            } else {
                None
            };
            sqlx::query(
                "INSERT INTO messaging_template_provider \
                 (id, uuid, tenant_id, organization_id, template_id, channel, provider, \
                  provider_template_id, provider_template_name, sync_status, sync_message, \
                  last_synced_at, created_by) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, \
                         CASE WHEN $6 = 'email' THEN 'synced' ELSE 'pending_approval' END, \
                         CASE WHEN $6 = 'email' THEN NULL ELSE 'provider_template_id_required' END, \
                         CASE WHEN $6 = 'email' THEN CURRENT_TIMESTAMP ELSE NULL END, $10) \
                 ON CONFLICT (tenant_id, organization_id, template_id, provider) DO UPDATE SET \
                    provider_template_id = CASE \
                        WHEN $11 AND $6 = 'email' THEN EXCLUDED.provider_template_id \
                        WHEN COALESCE(messaging_template_provider.provider_template_id, '') = '' \
                            THEN EXCLUDED.provider_template_id \
                        ELSE messaging_template_provider.provider_template_id END, \
                    provider_template_name = EXCLUDED.provider_template_name, \
                    sync_status = CASE \
                        WHEN $6 = 'email' THEN 'synced' \
                        WHEN COALESCE(messaging_template_provider.provider_template_id, '') <> '' \
                            THEN 'synced' \
                        ELSE 'pending_approval' END, \
                    sync_message = CASE \
                        WHEN $6 = 'email' THEN NULL \
                        WHEN COALESCE(messaging_template_provider.provider_template_id, '') <> '' \
                            THEN NULL \
                        ELSE 'provider_template_id_required' END, \
                    last_synced_at = CASE \
                        WHEN $6 = 'email' THEN CURRENT_TIMESTAMP \
                        WHEN COALESCE(messaging_template_provider.provider_template_id, '') <> '' \
                            THEN CURRENT_TIMESTAMP \
                        ELSE messaging_template_provider.last_synced_at END, \
                    updated_by = $10, \
                    updated_at = CURRENT_TIMESTAMP, \
                    version = messaging_template_provider.version + 1",
            )
            .bind(self.next_id())
            .bind(uuid())
            .bind(subject.tenant_id)
            .bind(subject.organization_id)
            .bind(template_id)
            .bind(&channel)
            .bind(provider)
            .bind(provider_template_id)
            .bind(&template_name)
            .bind(subject.operator_id)
            .bind(overwrite)
            .execute(&self.pool)
            .await
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        }
        self.list_template_providers(subject, template_id)
            .await
            .map(|items| TemplateProviderSyncResult {
                synced: items
                    .iter()
                    .filter(|item| item.sync_status == "synced")
                    .count(),
                pending_approval: items
                    .iter()
                    .filter(|item| item.sync_status == "pending_approval")
                    .count(),
                items,
            })
    }

    async fn update_template_provider(
        &self,
        subject: &MessagingAdminSubject,
        template_id: i64,
        provider: &str,
        command: &UpdateTemplateProviderCommand,
        _idempotency_key: &str,
    ) -> Result<TemplateProviderBindingItem, StoreError> {
        let (channel, _template_code, template_name) =
            self.template_identity(subject, template_id).await?;
        let provider = crate::ports::parse_template_channel_provider(&channel, provider)
            .map_err(StoreError::Invalid)?;
        let provider_template_id = command
            .provider_template_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        if provider_template_id
            .as_deref()
            .is_some_and(|value| value.chars().count() > 192)
        {
            return Err(StoreError::Invalid(
                "providerTemplateId must be at most 192 characters".to_owned(),
            ));
        }
        let provider_template_name = command
            .provider_template_name
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .unwrap_or(template_name);
        if provider_template_name.chars().count() > 192 {
            return Err(StoreError::Invalid(
                "providerTemplateName must be at most 192 characters".to_owned(),
            ));
        }
        let sync_status =
            crate::ports::parse_template_provider_sync_status(command.sync_status.as_deref())
                .map_err(StoreError::Invalid)?;
        let sync_status = if command.sync_status.is_none() {
            if provider_template_id.is_some() {
                "synced"
            } else {
                "pending_approval"
            }
        } else {
            sync_status
        };
        if sync_status == "synced" && provider_template_id.is_none() {
            return Err(StoreError::Invalid(
                "providerTemplateId is required when syncStatus is synced".to_owned(),
            ));
        }
        let row = sqlx::query(
            "INSERT INTO messaging_template_provider \
             (id, uuid, tenant_id, organization_id, template_id, channel, provider, \
              provider_template_id, provider_template_name, sync_status, sync_message, \
              last_synced_at, updated_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, \
                     CASE WHEN $10 = 'synced' THEN NULL ELSE 'provider_template_id_required' END, \
                     CASE WHEN $10 = 'synced' THEN CURRENT_TIMESTAMP ELSE NULL END, $11) \
             ON CONFLICT (tenant_id, organization_id, template_id, provider) DO UPDATE SET \
                provider_template_id = EXCLUDED.provider_template_id, \
                provider_template_name = EXCLUDED.provider_template_name, \
                sync_status = EXCLUDED.sync_status, \
                sync_message = EXCLUDED.sync_message, \
                last_synced_at = CASE \
                    WHEN EXCLUDED.sync_status = 'synced' THEN CURRENT_TIMESTAMP \
                    ELSE messaging_template_provider.last_synced_at END, \
                updated_by = EXCLUDED.updated_by, \
                updated_at = CURRENT_TIMESTAMP, \
                version = messaging_template_provider.version + 1 \
             RETURNING provider, provider_template_id, provider_template_name, sync_status, \
                       sync_message, last_synced_at, version",
        )
        .bind(self.next_id())
        .bind(uuid())
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(template_id)
        .bind(&channel)
        .bind(provider)
        .bind(&provider_template_id)
        .bind(&provider_template_name)
        .bind(sync_status)
        .bind(subject.operator_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        template_provider_binding_from_row(row)
            .map_err(|error| StoreError::Unavailable(error.to_string()))
    }

    async fn resolve_template_for_provider(
        &self,
        subject: &MessagingAdminSubject,
        channel: &str,
        template_code: &str,
        provider: &str,
    ) -> Result<(TemplateItem, TemplateProviderBindingItem), StoreError> {
        let channel = crate::ports::parse_channel(channel).map_err(StoreError::Invalid)?;
        let provider = crate::ports::parse_template_channel_provider(channel, provider)
            .map_err(StoreError::Invalid)?;
        let template_row = sqlx::query(
            "SELECT id, uuid, channel, template_code, name, subject, content, variables_json, \
                    approval_status, approval_note, status, version, created_at, updated_at, created_by \
             FROM messaging_template \
             WHERE tenant_id = $1 AND organization_id = $2 AND channel = $3 \
               AND template_code = $4 AND status = 'active' AND deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(channel)
        .bind(template_code)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| {
            StoreError::Invalid(format!(
                "active template `{template_code}` was not found for channel `{channel}`"
            ))
        })?;
        let template = template_item_from_row(template_row)
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        let binding_row = sqlx::query(
            "SELECT provider, provider_template_id, provider_template_name, sync_status, \
                    sync_message, last_synced_at, version \
             FROM messaging_template_provider \
             WHERE tenant_id = $1 AND organization_id = $2 AND template_id = $3 AND provider = $4",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(template.id.parse::<i64>().unwrap_or_default())
        .bind(provider)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| {
            StoreError::Invalid(format!(
                "template `{template_code}` is not registered with provider `{provider}`"
            ))
        })?;
        let binding = template_provider_binding_from_row(binding_row)
            .map_err(|error| StoreError::Unavailable(error.to_string()))?;
        if binding
            .provider_template_id
            .as_deref()
            .unwrap_or_default()
            .trim()
            .is_empty()
        {
            return Err(StoreError::Invalid(format!(
                "template `{template_code}` has no provider template id for `{provider}`"
            )));
        }
        if binding.sync_status != "synced" {
            return Err(StoreError::Invalid(format!(
                "template `{template_code}` is not synced for provider `{provider}`"
            )));
        }
        Ok((template, binding))
    }
}

struct EmailDispatchAccount {
    provider: String,
    config: serde_json::Value,
    secret_ciphertext: Option<String>,
    secret_key_id: Option<String>,
    from_address: Option<String>,
    from_name: Option<String>,
}

impl EmailDispatchAccount {
    fn config_str(&self, keys: &[&str]) -> Option<String> {
        keys.iter()
            .find_map(|key| self.config.get(*key))
            .and_then(|value| match value {
                serde_json::Value::String(text) => Some(text.trim().to_owned()),
                serde_json::Value::Number(number) => Some(number.to_string()),
                _ => None,
            })
            .filter(|value| !value.is_empty())
    }
}

struct SmsDispatchAccount {
    #[allow(dead_code)]
    account_id: i64,
    provider: String,
    config: serde_json::Value,
    sign_name: Option<String>,
    secret_ciphertext: Option<String>,
    secret_key_id: Option<String>,
}

impl SmsDispatchAccount {
    fn config_str(&self, keys: &[&str]) -> Option<String> {
        keys.iter()
            .find_map(|key| self.config.get(*key))
            .and_then(|value| match value {
                serde_json::Value::String(text) => Some(text.trim().to_owned()),
                serde_json::Value::Number(number) => Some(number.to_string()),
                _ => None,
            })
            .filter(|value| !value.is_empty())
    }
}

struct GenericHttpDispatchOutcome {
    provider: String,
    status: &'static str,
    provider_message_id: Option<String>,
    error_code: Option<String>,
    error_message: Option<String>,
}

/// Builds the body a `generic_http` SMS endpoint receives. Minimal and
/// documented on the provider account: target phone, rendered content,
/// signature/template routing metadata and correlation ids copied from
/// the outbound payload (`scenario`, `sceneCode`, `challengeId`,
/// `providerTemplateId`).
fn generic_http_dispatch_payload(
    target: &str,
    body: &str,
    sign_name: Option<&str>,
    payload_json: &serde_json::Value,
) -> serde_json::Value {
    let pick = |key: &str| {
        payload_json
            .get(key)
            .cloned()
            .unwrap_or(serde_json::Value::Null)
    };
    serde_json::json!({
        "target": target,
        "phone": target,
        "content": body,
        "body": body,
        "signName": sign_name,
        "scenario": pick("scenario"),
        "sceneCode": pick("sceneCode"),
        "templateCode": pick("templateCode"),
        "providerTemplateId": pick("providerTemplateId"),
        "challengeId": pick("challengeId"),
    })
}

impl PostgresMessagingAdminStore {
    /// Resolves the SMS account a send should dispatch through: an
    /// explicit provider first, then the routing chain for the send
    /// scenario, then any enabled `generic_http` account.
    async fn resolve_sms_dispatch_account(
        &self,
        subject: &MessagingAdminSubject,
        command: &SendOutboundMessageCommand,
    ) -> Option<SmsDispatchAccount> {
        if let Some(provider) = command
            .provider
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            let account_id = sqlx::query_scalar::<_, i64>(
                "SELECT id FROM messaging_sms_account \
                 WHERE tenant_id = $1 AND organization_id = $2 AND provider = $3 \
                   AND enabled = TRUE AND deleted_at IS NULL \
                 ORDER BY id LIMIT 1",
            )
            .bind(subject.tenant_id)
            .bind(subject.organization_id)
            .bind(provider)
            .fetch_optional(&self.pool)
            .await
            .ok()
            .flatten();
            if let Some(account_id) = account_id {
                return self.sms_dispatch_account_row(subject, account_id).await;
            }
        }

        let scenario = match command.scenario.as_deref() {
            Some("verification_code") => "verification_code",
            Some("system_notification") => "system_notification",
            Some("marketing") => "marketing",
            _ => "default",
        };
        let chain_value = sqlx::query_scalar::<_, serde_json::Value>(
            "SELECT chain_json FROM messaging_sms_send_rule \
             WHERE tenant_id = $1 AND organization_id = $2 AND scenario = $3 \
               AND enabled = TRUE \
             ORDER BY id LIMIT 1",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(scenario)
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten();
        if let Some(chain_value) = chain_value {
            if let Some(step) = chain_steps(&chain_value)
                .into_iter()
                .find(|step| step.enabled)
            {
                if let Some(resolved) = self.sms_dispatch_account_row(subject, step.id).await {
                    return Some(resolved);
                }
            }
        }

        let account_id = sqlx::query_scalar::<_, i64>(
            "SELECT id FROM messaging_sms_account \
             WHERE tenant_id = $1 AND organization_id = $2 AND provider = 'generic_http' \
               AND enabled = TRUE AND deleted_at IS NULL \
             ORDER BY id LIMIT 1",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten()?;
        self.sms_dispatch_account_row(subject, account_id).await
    }

    async fn sms_dispatch_account_row(
        &self,
        subject: &MessagingAdminSubject,
        account_id: i64,
    ) -> Option<SmsDispatchAccount> {
        let row = sqlx::query(
            "SELECT provider, config_json, secret_ciphertext, secret_key_id \
             FROM messaging_sms_account \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 \
               AND enabled = TRUE AND deleted_at IS NULL",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .ok()??;
        let sign_name = sqlx::query_scalar::<_, String>(
            "SELECT sign_name FROM messaging_sms_signature \
             WHERE account_id = $1 AND tenant_id = $2 AND organization_id = $3 \
               AND enabled = TRUE \
             ORDER BY id LIMIT 1",
        )
        .bind(account_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten();
        Some(SmsDispatchAccount {
            account_id,
            provider: row.get(0),
            config: row.get(1),
            sign_name,
            secret_ciphertext: row.get(2),
            secret_key_id: row.get(3),
        })
    }

    /// Attempts one SMS dispatch for an already-recorded outbound
    /// message. `None` means no dispatch was attempted (no resolvable
    /// account, incomplete credentials, or a provider without a wired
    /// adapter) and the record stays `queued` (sending).
    async fn dispatch_sms_provider(
        &self,
        subject: &MessagingAdminSubject,
        command: &SendOutboundMessageCommand,
        resolved_body: &str,
        payload_json: &serde_json::Value,
    ) -> Option<GenericHttpDispatchOutcome> {
        let account = self.resolve_sms_dispatch_account(subject, command).await?;
        match account.provider.as_str() {
            "generic_http" => {
                self.dispatch_generic_http_sms(
                    subject,
                    command,
                    resolved_body,
                    payload_json,
                    account,
                )
                .await
            }
            "aliyun" => {
                self.dispatch_aliyun_sms(subject, command, resolved_body, payload_json, account)
                    .await
            }
            "tencent" => {
                self.dispatch_tencent_sms(subject, command, resolved_body, payload_json, account)
                    .await
            }
            _ => None,
        }
    }

    fn decoded_account_secret(
        &self,
        subject: &MessagingAdminSubject,
        account: &SmsDispatchAccount,
    ) -> Option<String> {
        self.decoded_secret_parts(
            subject,
            "sms",
            account.secret_ciphertext.as_deref(),
            account.secret_key_id.as_deref(),
        )
    }

    fn decoded_secret_parts(
        &self,
        subject: &MessagingAdminSubject,
        channel: &str,
        ciphertext: Option<&str>,
        key_id: Option<&str>,
    ) -> Option<String> {
        let key_id = key_id?;
        let ciphertext = ciphertext?;
        self.secret_codec
            .decode(
                &self.channel_secret_context(subject, channel),
                key_id,
                ciphertext,
            )
            .ok()
            .filter(|value| !value.trim().is_empty())
    }

    async fn resolve_email_dispatch_account(
        &self,
        subject: &MessagingAdminSubject,
        command: &SendOutboundMessageCommand,
    ) -> Option<EmailDispatchAccount> {
        // Explicit provider: its first enabled sender identity.
        if let Some(provider) = command
            .provider
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            let sender_id = sqlx::query_scalar::<_, i64>(
                "SELECT s.id FROM messaging_email_sender s \
                 JOIN messaging_email_account a ON a.id = s.account_id \
                 WHERE a.tenant_id = $1 AND a.organization_id = $2 AND a.provider = $3 \
                   AND a.enabled = TRUE AND a.deleted_at IS NULL \
                   AND s.enabled = TRUE AND s.deleted_at IS NULL \
                 ORDER BY s.id LIMIT 1",
            )
            .bind(subject.tenant_id)
            .bind(subject.organization_id)
            .bind(provider)
            .fetch_optional(&self.pool)
            .await
            .ok()
            .flatten();
            if let Some(sender_id) = sender_id {
                if let Some(resolved) = self
                    .email_dispatch_account_for_sender(subject, sender_id)
                    .await
                {
                    return Some(resolved);
                }
            }
            // An explicit provider must never silently fall through to a
            // different provider's sender: resolve the account itself
            // (sender taken from its configured username, if any).
            let row = sqlx::query(
                "SELECT provider, config_json, secret_ciphertext, secret_key_id \
                 FROM messaging_email_account \
                 WHERE tenant_id = $1 AND organization_id = $2 AND provider = $3 \
                   AND enabled = TRUE AND deleted_at IS NULL \
                 ORDER BY id LIMIT 1",
            )
            .bind(subject.tenant_id)
            .bind(subject.organization_id)
            .bind(provider)
            .fetch_optional(&self.pool)
            .await
            .ok()
            .flatten();
            if let Some(row) = row {
                let config: serde_json::Value = row.get(1);
                let from_address = config
                    .get("username")
                    .and_then(serde_json::Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned);
                return Some(EmailDispatchAccount {
                    provider: row.get(0),
                    config,
                    secret_ciphertext: row.get(2),
                    secret_key_id: row.get(3),
                    from_address,
                    from_name: None,
                });
            }
            return None;
        }

        // Routing chain for the send scenario, then any enabled sender.
        let scenario = match command.scenario.as_deref() {
            Some("verification_code") => "verification_code",
            Some("system_notification") => "system_notification",
            Some("marketing") => "marketing",
            _ => "default",
        };
        let chain_value = sqlx::query_scalar::<_, serde_json::Value>(
            "SELECT chain_json FROM messaging_email_send_rule \
             WHERE tenant_id = $1 AND organization_id = $2 AND scenario = $3 \
               AND enabled = TRUE \
             ORDER BY id LIMIT 1",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(scenario)
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten();
        if let Some(chain_value) = chain_value {
            for step in chain_steps(&chain_value) {
                if !step.enabled {
                    continue;
                }
                if let Some(resolved) = self
                    .email_dispatch_account_for_sender(subject, step.id)
                    .await
                {
                    return Some(resolved);
                }
            }
        }

        let sender_id = sqlx::query_scalar::<_, i64>(
            "SELECT s.id FROM messaging_email_sender s \
             JOIN messaging_email_account a ON a.id = s.account_id \
             WHERE s.tenant_id = $1 AND s.organization_id = $2 \
               AND s.enabled = TRUE AND s.deleted_at IS NULL \
               AND a.enabled = TRUE AND a.deleted_at IS NULL \
             ORDER BY s.id LIMIT 1",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten()?;
        self.email_dispatch_account_for_sender(subject, sender_id)
            .await
    }

    async fn email_dispatch_account_for_sender(
        &self,
        subject: &MessagingAdminSubject,
        sender_id: i64,
    ) -> Option<EmailDispatchAccount> {
        let row = sqlx::query(
            "SELECT a.provider, a.config_json, a.secret_ciphertext, a.secret_key_id, \
                    s.from_address, s.from_name \
             FROM messaging_email_sender s \
             JOIN messaging_email_account a ON a.id = s.account_id \
             WHERE s.id = $1 AND s.tenant_id = $2 AND s.organization_id = $3 \
               AND s.enabled = TRUE AND s.deleted_at IS NULL \
               AND a.enabled = TRUE AND a.deleted_at IS NULL",
        )
        .bind(sender_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .ok()??;
        Some(EmailDispatchAccount {
            provider: row.get(0),
            config: row.get(1),
            secret_ciphertext: row.get(2),
            secret_key_id: row.get(3),
            from_address: row.get(4),
            from_name: row.get(5),
        })
    }

    /// Attempts one email dispatch for an already-recorded outbound
    /// message. `None` means no dispatch was attempted (no resolvable
    /// account or incomplete configuration) and the record stays
    /// `queued`.
    async fn dispatch_email_provider(
        &self,
        subject: &MessagingAdminSubject,
        command: &SendOutboundMessageCommand,
        resolved_subject: Option<&str>,
        resolved_body: &str,
    ) -> Option<GenericHttpDispatchOutcome> {
        let account = self
            .resolve_email_dispatch_account(subject, command)
            .await?;
        let provider = account.provider.clone();
        let failed = |error_code: &str, error_message: String| GenericHttpDispatchOutcome {
            provider: provider.clone(),
            status: "failed",
            provider_message_id: None,
            error_code: Some(error_code.to_owned()),
            error_message: Some(error_message),
        };
        let from_address = account
            .from_address
            .clone()
            .filter(|value| !value.trim().is_empty())
            .or_else(|| account.config_str(&["fromAddress", "from_address", "username", "user"]))?;
        let subject_line = resolved_subject
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("Notification");
        let secret = self.decoded_secret_parts(
            subject,
            "email",
            account.secret_ciphertext.as_deref(),
            account.secret_key_id.as_deref(),
        );
        let transport = account
            .config_str(&["transport"])
            .unwrap_or_default()
            .to_ascii_lowercase();
        let http_providers = ["sendgrid", "resend", "mailgun", "postmark"];

        if transport == "http_api" || http_providers.contains(&provider.as_str()) {
            if !http_providers.contains(&provider.as_str()) {
                return None;
            }
            let secret = secret?;
            return match sdkwork_iam_web_adapter::send_email_http_api(
                &provider,
                &account.config,
                Some(secret.as_str()),
                &from_address,
                account.from_name.as_deref(),
                command.target.trim(),
                subject_line,
                resolved_body,
            )
            .await
            {
                Ok(provider_message_id) => Some(GenericHttpDispatchOutcome {
                    provider: provider.clone(),
                    status: "sent",
                    provider_message_id,
                    error_code: None,
                    error_message: None,
                }),
                Err(error) if error.starts_with("not_configured:") => None,
                Err(error) => Some(failed("provider_request_failed", error)),
            };
        }

        // SMTP-family providers.
        let host = account.config_str(&["host", "smtpHost", "smtp_host"])?;
        let encryption = sdkwork_iam_web_adapter::SmtpEncryption::from_config(
            account.config_str(&["encryption"]).as_deref(),
        );
        let port = account
            .config_str(&["port", "smtpPort", "smtp_port"])
            .and_then(|value| value.parse::<u16>().ok())
            .unwrap_or_else(|| encryption.default_port());
        let configured_username = account.config_str(&["username", "user", "account"]);
        if configured_username.is_some() && secret.is_none() {
            return None;
        }
        let username =
            configured_username.or_else(|| secret.as_ref().map(|_| from_address.clone()));
        let smtp_config = sdkwork_iam_web_adapter::SmtpDeliveryConfig {
            host,
            port,
            encryption,
            username,
            secret,
        };
        match sdkwork_iam_web_adapter::send_email_smtp(
            smtp_config,
            &from_address,
            account.from_name.as_deref(),
            command.target.trim(),
            subject_line,
            resolved_body,
        )
        .await
        {
            Ok(provider_message_id) => Some(GenericHttpDispatchOutcome {
                provider: provider.clone(),
                status: "sent",
                provider_message_id,
                error_code: None,
                error_message: None,
            }),
            Err(error) => Some(failed("provider_smtp_error", error)),
        }
    }

    async fn resolve_dispatch_template_binding(
        &self,
        subject: &MessagingAdminSubject,
        template_code: &str,
        provider: &str,
    ) -> Option<String> {
        sqlx::query_scalar::<_, String>(
            "SELECT tp.provider_template_id FROM messaging_template_provider tp \
             JOIN messaging_template t ON t.id = tp.template_id \
             WHERE t.tenant_id = $1 AND t.organization_id = $2 \
               AND t.template_code = $3 AND t.channel = 'sms' \
               AND tp.provider = $4 AND tp.sync_status = 'synced' \
               AND tp.provider_template_id IS NOT NULL \
             ORDER BY tp.id LIMIT 1",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(template_code)
        .bind(provider)
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten()
        .filter(|value| !value.trim().is_empty())
    }

    async fn dispatch_generic_http_sms(
        &self,
        subject: &MessagingAdminSubject,
        command: &SendOutboundMessageCommand,
        resolved_body: &str,
        payload_json: &serde_json::Value,
        account: SmsDispatchAccount,
    ) -> Option<GenericHttpDispatchOutcome> {
        let provider = account.provider.clone();
        let sign_name = account.sign_name.clone();
        let failed = |error_code: &str, error_message: String| GenericHttpDispatchOutcome {
            provider: provider.clone(),
            status: "failed",
            provider_message_id: None,
            error_code: Some(error_code.to_owned()),
            error_message: Some(error_message),
        };
        let endpoint = account.config_str(&["endpoint", "url", "apiBaseUrl", "api_base_url"]);
        let Some(endpoint) = endpoint else {
            // Not configured successfully: stay queued (sending).
            return None;
        };
        let mut effective_payload = payload_json.clone();
        if let Some(template_code) = payload_json
            .get("templateCode")
            .and_then(serde_json::Value::as_str)
        {
            if let Some(binding_id) = self
                .resolve_dispatch_template_binding(subject, template_code, "generic_http")
                .await
            {
                effective_payload["providerTemplateId"] = serde_json::Value::String(binding_id);
            }
        }
        let payload = generic_http_dispatch_payload(
            command.target.trim(),
            resolved_body,
            sign_name.as_deref(),
            &effective_payload,
        );
        let client = match reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
        {
            Ok(client) => client,
            Err(error) => {
                return Some(failed(
                    "provider_request_failed",
                    format!("failed to build SMS provider HTTP client: {error}"),
                ));
            }
        };
        let mut request = client.post(endpoint.clone()).json(&payload);
        let config_token = account.config_str(&["token", "apiKey", "api_key"]);
        if let Some(token) = self
            .decoded_account_secret(subject, &account)
            .or(config_token)
        {
            request = request.bearer_auth(token);
        }
        match request.send().await {
            Ok(response) => {
                let status = response.status();
                if status.is_success() {
                    let provider_message_id = response
                        .json::<serde_json::Value>()
                        .await
                        .ok()
                        .and_then(|value| {
                            ["id", "messageId", "requestId", "bizId", "code"]
                                .iter()
                                .find_map(|key| value.get(*key))
                                .map(|item| match item {
                                    serde_json::Value::String(text) => text.clone(),
                                    serde_json::Value::Number(number) => number.to_string(),
                                    _ => String::new(),
                                })
                                .filter(|text| !text.is_empty())
                        })
                        .map(|text| text.chars().take(256).collect());
                    Some(GenericHttpDispatchOutcome {
                        provider: provider.clone(),
                        status: "sent",
                        provider_message_id,
                        error_code: None,
                        error_message: None,
                    })
                } else {
                    let detail = response.text().await.unwrap_or_default();
                    Some(failed(
                        &format!("provider_http_{}", status.as_u16()),
                        format!("generic_http SMS provider responded {status}: {detail}"),
                    ))
                }
            }
            Err(error) => Some(failed(
                "provider_request_failed",
                format!("generic_http SMS provider request to {endpoint} failed: {error}"),
            )),
        }
    }

    async fn dispatch_aliyun_sms(
        &self,
        subject: &MessagingAdminSubject,
        command: &SendOutboundMessageCommand,
        resolved_body: &str,
        payload_json: &serde_json::Value,
        account: SmsDispatchAccount,
    ) -> Option<GenericHttpDispatchOutcome> {
        let provider = account.provider.clone();
        let failed = |error_code: &str, error_message: String| GenericHttpDispatchOutcome {
            provider: provider.clone(),
            status: "failed",
            provider_message_id: None,
            error_code: Some(error_code.to_owned()),
            error_message: Some(error_message),
        };
        let (Some(access_key_id), Some(access_key_secret), Some(sign_name)) = (
            account.config_str(&["accessKeyId", "access_key_id"]),
            self.decoded_account_secret(subject, &account),
            account.sign_name.clone(),
        ) else {
            // Credentials/signature incomplete: stay queued (sending).
            return None;
        };
        let template_code = command
            .template_code
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .or_else(|| {
                payload_json
                    .get("templateCode")
                    .and_then(serde_json::Value::as_str)
            });
        let Some(template_code) = template_code else {
            return Some(failed(
                "provider_template_not_configured",
                "aliyun SMS dispatch requires a template code".to_owned(),
            ));
        };
        let Some(provider_template_id) = self
            .resolve_dispatch_template_binding(subject, template_code, "aliyun")
            .await
        else {
            return Some(failed(
                "provider_template_not_configured",
                format!(
                    "no synced template binding exists for provider `aliyun` template `{template_code}`"
                ),
            ));
        };
        let code = sdkwork_iam_web_adapter::extract_verification_code_from_body(resolved_body);
        let template_param = match code.as_deref() {
            Some(code) => serde_json::json!({ "code": code }).to_string(),
            None => serde_json::json!({ "content": resolved_body }).to_string(),
        };
        let region_id = account
            .config_str(&["region", "regionId", "region_id"])
            .unwrap_or_else(|| "cn-hangzhou".to_owned());
        let endpoint = account
            .config_str(&["endpoint", "url"])
            .unwrap_or_else(|| "https://dysmsapi.aliyuncs.com".to_owned());
        let phone_number = command.target.trim().trim_start_matches('+').to_owned();
        let timestamp = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let params = sdkwork_iam_web_adapter::aliyun_sms_signed_params(
            &access_key_id,
            &access_key_secret,
            &region_id,
            &phone_number,
            &sign_name,
            &provider_template_id,
            &template_param,
            &uuid(),
            &timestamp,
        );
        let client = match reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
        {
            Ok(client) => client,
            Err(error) => {
                return Some(failed(
                    "provider_request_failed",
                    format!("failed to build SMS provider HTTP client: {error}"),
                ));
            }
        };
        match client.post(&endpoint).form(&params).send().await {
            Ok(response) => {
                let http_status = response.status();
                let body: serde_json::Value = response.json().await.unwrap_or_default();
                let provider_code = body
                    .get("Code")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default();
                if http_status.is_success() && provider_code == "OK" {
                    Some(GenericHttpDispatchOutcome {
                        provider: provider.clone(),
                        status: "sent",
                        provider_message_id: body
                            .get("BizId")
                            .and_then(serde_json::Value::as_str)
                            .map(str::to_owned),
                        error_code: None,
                        error_message: None,
                    })
                } else {
                    let message = body
                        .get("Message")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("no provider message");
                    let error_code = if provider_code.is_empty() {
                        format!("provider_http_{}", http_status.as_u16())
                    } else {
                        provider_code.to_owned()
                    };
                    Some(failed(
                        &error_code,
                        format!("aliyun SMS provider responded {http_status}: {message}"),
                    ))
                }
            }
            Err(error) => Some(failed(
                "provider_request_failed",
                format!("aliyun SMS provider request to {endpoint} failed: {error}"),
            )),
        }
    }

    async fn dispatch_tencent_sms(
        &self,
        subject: &MessagingAdminSubject,
        command: &SendOutboundMessageCommand,
        resolved_body: &str,
        payload_json: &serde_json::Value,
        account: SmsDispatchAccount,
    ) -> Option<GenericHttpDispatchOutcome> {
        let provider = account.provider.clone();
        let failed = |error_code: &str, error_message: String| GenericHttpDispatchOutcome {
            provider: provider.clone(),
            status: "failed",
            provider_message_id: None,
            error_code: Some(error_code.to_owned()),
            error_message: Some(error_message),
        };
        let (Some(secret_id), Some(app_id), Some(secret_key), Some(sign_name)) = (
            account.config_str(&["secretId", "secret_id"]),
            account.config_str(&["appId", "sdkAppId", "sdk_app_id", "app_id"]),
            self.decoded_account_secret(subject, &account),
            account.sign_name.clone(),
        ) else {
            return None;
        };
        let template_code = command
            .template_code
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .or_else(|| {
                payload_json
                    .get("templateCode")
                    .and_then(serde_json::Value::as_str)
            });
        let Some(template_code) = template_code else {
            return Some(failed(
                "provider_template_not_configured",
                "tencent SMS dispatch requires a template code".to_owned(),
            ));
        };
        let Some(provider_template_id) = self
            .resolve_dispatch_template_binding(subject, template_code, "tencent")
            .await
        else {
            return Some(failed(
                "provider_template_not_configured",
                format!(
                    "no synced template binding exists for provider `tencent` template `{template_code}`"
                ),
            ));
        };
        let code = sdkwork_iam_web_adapter::extract_verification_code_from_body(resolved_body);
        let template_params: Vec<String> = match code {
            Some(code) => vec![code],
            None => vec![resolved_body.to_owned()],
        };
        let region = account
            .config_str(&["region", "regionId", "region_id"])
            .unwrap_or_else(|| "ap-guangzhou".to_owned());
        let endpoint = account
            .config_str(&["endpoint", "url"])
            .unwrap_or_else(|| "https://sms.tencentcloudapi.com".to_owned());
        let host = endpoint
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .split('/')
            .next()
            .unwrap_or("sms.tencentcloudapi.com")
            .to_owned();
        let target = command.target.trim();
        let phone_number = if let Some(rest) = target.strip_prefix('+') {
            format!("+{rest}")
        } else if target.len() == 11 && target.bytes().all(|byte| byte.is_ascii_digit()) {
            format!("+86{target}")
        } else {
            target.to_owned()
        };
        let payload = serde_json::json!({
            "PhoneNumberSet": [phone_number],
            "SdkAppId": app_id,
            "SignName": sign_name,
            "TemplateId": provider_template_id,
            "TemplateParamSet": template_params,
        })
        .to_string();
        let headers = sdkwork_iam_web_adapter::tencent_sms_headers(
            &secret_id,
            &secret_key,
            &region,
            &host,
            &payload,
            Utc::now().timestamp(),
        );
        let client = match reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
        {
            Ok(client) => client,
            Err(error) => {
                return Some(failed(
                    "provider_request_failed",
                    format!("failed to build SMS provider HTTP client: {error}"),
                ));
            }
        };
        let mut request = client.post(&endpoint).body(payload);
        for (name, value) in headers {
            request = request.header(name, value);
        }
        match request.send().await {
            Ok(response) => {
                let http_status = response.status();
                let body: serde_json::Value = response.json().await.unwrap_or_default();
                let inner = body.get("Response").cloned().unwrap_or_default();
                let first_status = inner
                    .get("SendStatus")
                    .and_then(serde_json::Value::as_array)
                    .and_then(|items| items.first())
                    .cloned()
                    .unwrap_or_default();
                let code_value = first_status
                    .get("Code")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default();
                if http_status.is_success() && code_value == "Ok" {
                    Some(GenericHttpDispatchOutcome {
                        provider: provider.clone(),
                        status: "sent",
                        provider_message_id: first_status
                            .get("SerialNo")
                            .and_then(serde_json::Value::as_str)
                            .map(str::to_owned),
                        error_code: None,
                        error_message: None,
                    })
                } else {
                    let (error_code, error_message) = match inner.get("Error") {
                        Some(error) => (
                            error
                                .get("Code")
                                .and_then(serde_json::Value::as_str)
                                .filter(|value| !value.is_empty())
                                .map(str::to_owned),
                            error
                                .get("Message")
                                .and_then(serde_json::Value::as_str)
                                .unwrap_or("no provider message")
                                .to_owned(),
                        ),
                        None => (
                            None,
                            first_status
                                .get("Message")
                                .and_then(serde_json::Value::as_str)
                                .unwrap_or("no provider message")
                                .to_owned(),
                        ),
                    };
                    Some(failed(
                        error_code.as_deref().unwrap_or("provider_error"),
                        format!("tencent SMS provider responded {http_status}: {error_message}"),
                    ))
                }
            }
            Err(error) => Some(failed(
                "provider_request_failed",
                format!("tencent SMS provider request to {endpoint} failed: {error}"),
            )),
        }
    }

    async fn template_channel(
        &self,
        subject: &MessagingAdminSubject,
        template_id: i64,
    ) -> Result<String, StoreError> {
        sqlx::query_scalar(
            "SELECT channel FROM messaging_template \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(template_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| StoreError::NotFound("template not found".to_owned()))
    }

    async fn template_identity(
        &self,
        subject: &MessagingAdminSubject,
        template_id: i64,
    ) -> Result<(String, String, String), StoreError> {
        let row = sqlx::query(
            "SELECT channel, template_code, name FROM messaging_template \
             WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 AND deleted_at IS NULL",
        )
        .bind(template_id)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| StoreError::Unavailable(error.to_string()))?
        .ok_or_else(|| StoreError::NotFound("template not found".to_owned()))?;
        Ok((
            row.get("channel"),
            row.get("template_code"),
            row.get("name"),
        ))
    }
}

fn template_providers_for_channel(channel: &str) -> Vec<&'static str> {
    match channel {
        "email" => crate::application::provider_defaults::EMAIL_PROVIDER_DEFAULTS
            .iter()
            .map(|preset| preset.provider)
            .collect(),
        "sms" => crate::application::provider_defaults::SMS_PROVIDER_DEFAULTS
            .iter()
            .map(|preset| preset.provider)
            .collect(),
        _ => Vec::new(),
    }
}

fn template_provider_priority(channel: &str, provider: &str) -> usize {
    match channel {
        "email" => crate::application::provider_defaults::email_provider_priority(provider),
        "sms" => crate::application::provider_defaults::sms_provider_priority(provider),
        _ => usize::MAX,
    }
}

fn template_provider_binding_from_row(
    row: sqlx::postgres::PgRow,
) -> Result<TemplateProviderBindingItem, sqlx::Error> {
    Ok(TemplateProviderBindingItem {
        provider: row.get("provider"),
        provider_template_id: row.get("provider_template_id"),
        provider_template_name: row.get("provider_template_name"),
        sync_status: row.get("sync_status"),
        sync_message: row.get("sync_message"),
        last_synced_at: row
            .get::<Option<chrono::DateTime<chrono::Utc>>, _>("last_synced_at")
            .map(rfc3339),
        version: row.get::<i64, _>("version").to_string(),
    })
}

fn extract_template_variables(content: &str) -> Vec<String> {
    let mut variables = Vec::new();
    let bytes = content.as_bytes();
    let mut index = 0;
    while index + 3 < bytes.len() {
        if bytes[index] == b'{' && bytes[index + 1] == b'{' {
            if let Some(end) = content[index + 2..].find("}}") {
                let name = content[index + 2..index + 2 + end].trim();
                if !name.is_empty() && !variables.iter().any(|existing: &String| existing == name) {
                    variables.push(name.to_owned());
                }
                index += 2 + end + 2;
                continue;
            }
        }
        index += 1;
    }
    variables
}

fn sms_signature_item_from_row(
    row: sqlx::postgres::PgRow,
) -> Result<SmsSignatureItem, sqlx::Error> {
    Ok(SmsSignatureItem {
        id: row.get::<i64, _>("id").to_string(),
        account_id: row.get::<i64, _>("account_id").to_string(),
        account_name: row.get("account_name"),
        sign_name: row.get("sign_name"),
        enabled: row.get("enabled"),
        provider_account_id: row.get::<Option<String>, _>("provider_account_id"),
        provider_account_ready: row
            .get::<Option<bool>, _>("provider_account_ready")
            .unwrap_or(false),
        is_default: row.get("is_default"),
        version: row.get::<i64, _>("version").to_string(),
        created_at: rfc3339(row.get("created_at")),
        updated_at: rfc3339(row.get("updated_at")),
    })
}

fn email_sender_item_from_row(row: sqlx::postgres::PgRow) -> Result<EmailSenderItem, sqlx::Error> {
    Ok(EmailSenderItem {
        id: row.get::<i64, _>("id").to_string(),
        account_id: row.get::<i64, _>("account_id").to_string(),
        account_name: row.get("account_name"),
        from_address: row.get("from_address"),
        from_name: row.get("from_name"),
        enabled: row.get("enabled"),
        version: row.get::<i64, _>("version").to_string(),
        created_at: rfc3339(row.get("created_at")),
        updated_at: rfc3339(row.get("updated_at")),
    })
}

fn template_item_from_row(row: sqlx::postgres::PgRow) -> Result<TemplateItem, sqlx::Error> {
    Ok(TemplateItem {
        id: row.get::<i64, _>("id").to_string(),
        channel: row.get("channel"),
        template_code: row.get("template_code"),
        name: row.get("name"),
        subject: row.get("subject"),
        content: row.get("content"),
        variables: row
            .get::<serde_json::Value, _>("variables_json")
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default(),
        approval_status: row.get("approval_status"),
        approval_note: row.get("approval_note"),
        status: row.get("status"),
        version: row.get::<i64, _>("version").to_string(),
        created_at: rfc3339(row.get("created_at")),
        updated_at: rfc3339(row.get("updated_at")),
        created_by: row
            .get::<Option<i64>, _>("created_by")
            .map(|value| value.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_chain_arrays_enable_every_step() {
        let steps = chain_steps(&serde_json::json!(["10", "20"]));
        assert_eq!(
            steps,
            vec![
                StoredSendRuleStep {
                    id: 10,
                    enabled: true
                },
                StoredSendRuleStep {
                    id: 20,
                    enabled: true
                }
            ]
        );
    }

    #[test]
    fn object_chain_preserves_step_enablement() {
        let steps = chain_steps(&serde_json::json!([
            { "id": "10", "enabled": false },
            { "id": "20", "enabled": true }
        ]));
        assert_eq!(
            steps,
            vec![
                StoredSendRuleStep {
                    id: 10,
                    enabled: false
                },
                StoredSendRuleStep {
                    id: 20,
                    enabled: true
                }
            ]
        );
        // A missing `enabled` flag defaults to active (forward-compatible).
        let steps = chain_steps(&serde_json::json!([{ "id": "30" }]));
        assert!(steps[0].enabled);
    }

    #[test]
    fn chain_serialization_uses_the_object_shape() {
        let value = chain_json(&[
            StoredSendRuleStep {
                id: 10,
                enabled: true,
            },
            StoredSendRuleStep {
                id: 20,
                enabled: false,
            },
        ]);
        assert_eq!(
            value,
            serde_json::json!([
                { "id": "10", "enabled": true },
                { "id": "20", "enabled": false }
            ])
        );
    }

    #[test]
    fn extend_chain_preserves_existing_order_and_disablement() {
        let mut priorities = HashMap::new();
        priorities.insert(1, 0);
        priorities.insert(2, 1);
        priorities.insert(3, 2);
        let existing = vec![
            StoredSendRuleStep {
                id: 1,
                enabled: true,
            },
            StoredSendRuleStep {
                id: 2,
                enabled: false,
            },
        ];
        let (steps, changed) = extend_chain(&existing, 3, &priorities);
        assert!(changed);
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0].id, 1);
        assert_eq!(steps[1].id, 2);
        assert!(!steps[1].enabled, "existing step disablement is preserved");
        assert_eq!(steps[2].id, 3);

        let (unchanged, changed) = extend_chain(&steps, 2, &priorities);
        assert!(!changed, "an existing step must not be appended again");
        assert_eq!(unchanged, steps);
    }

    #[test]
    fn body_preview_collapses_whitespace_and_truncates() {
        assert_eq!(body_preview("hello \n  world"), "hello world");
        assert_eq!(body_preview("<p>hello</p> \n <b>world</b>"), "hello world");
        assert_eq!(body_preview("<p>only</p>"), "only");
        assert_eq!(
            strip_html_text("<p>a</p>\n<b>b</b>"),
            "a b",
            "full plain text keeps all content"
        );
        let long = "x".repeat(200);
        let preview = body_preview(&long);
        assert!(preview.ends_with('…'));
        assert_eq!(preview.chars().count(), 161);
    }

    #[test]
    fn keyword_patterns_escape_like_metacharacters() {
        assert_eq!(escape_like_pattern("100%_done\\"), "100\\%\\_done\\\\");
        assert_eq!(escape_like_pattern("plain"), "plain");
    }

    #[test]
    fn generic_http_dispatch_payload_carries_content_and_correlation() {
        let payload = generic_http_dispatch_payload(
            "13800000000",
            "您的验证码为 123456",
            Some("SDKWork"),
            &serde_json::json!({
                "scenario": "verification_code",
                "sceneCode": "REGISTER",
                "templateCode": "verification_code",
                "providerTemplateId": "SMS_001",
                "challengeId": "challenge-1",
            }),
        );
        assert_eq!(payload["target"], "13800000000");
        assert_eq!(payload["content"], "您的验证码为 123456");
        assert_eq!(payload["signName"], "SDKWork");
        assert_eq!(payload["scenario"], "verification_code");
        assert_eq!(payload["sceneCode"], "REGISTER");
        assert_eq!(payload["providerTemplateId"], "SMS_001");
        assert_eq!(payload["challengeId"], "challenge-1");
    }
}
