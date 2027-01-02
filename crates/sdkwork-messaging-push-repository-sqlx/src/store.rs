//! SQLx/PostgreSQL implementation of [`PushStore`].

use async_trait::async_trait;
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use sdkwork_messaging_push_service::domain::{
    ApplicationPatchRecord, CredentialAuthRecord, DeliveryResultRecord, DueDeliveryRecord,
    EndpointDeliveryRecord, EndpointFilter, EndpointPatchRecord, EnvironmentPatchRecord,
    MessageFilter, NewApplicationRecord, NewCredentialRecord, NewDeliveryRecord, NewEndpointRecord,
    NewMessageRecord, NewProviderAccountRecord, NewReceiptRecord, NewTemplateRecord,
    ProviderAccountSecretRecord, PushAdminSubject, PushApplicationView, PushCredentialView,
    PushDashboardBreakdown, PushDashboardStatus, PushDashboardView, PushDeliveryView,
    PushEndpointView, PushEnvironmentView, PushMessageView, PushPage, PushProviderAccountView,
    PushScope, PushTargetSpec, PushTemplateView, PushUsageExportDaily, PushUsageExportView,
    PushUsageView, ScheduledMessageRecord, UpdateProviderAccountRecord, UpdateTemplateRecord,
};
use sdkwork_messaging_push_service::error::PushError;
use sdkwork_messaging_push_service::ports::PushStore;
use serde_json::Value;
use sqlx::{PgPool, Row};

// Every dynamic SQL fragment is a compile-time column-list constant declared in
// this module; no request value is ever interpolated into SQL text.
macro_rules! safe_sql {
    ($($arg:tt)*) => {
        sqlx::AssertSqlSafe(format!($($arg)*))
    };
}

/// PostgreSQL-backed cloud push store.
#[derive(Clone)]
pub struct PostgresPushStore {
    pool: PgPool,
}

impl PostgresPushStore {
    /// Creates a store over an existing PostgreSQL pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn store_error() -> PushError {
    PushError::unavailable("push storage is temporarily unavailable")
}

fn parse_version(value: &str) -> Result<i64, PushError> {
    value
        .trim()
        .parse::<i64>()
        .map_err(|_| PushError::bad_request("expectedVersion must be a decimal int64 string"))
}

fn optional_parse_version(value: Option<&str>) -> Result<Option<i64>, PushError> {
    value.map(parse_version).transpose()
}

fn rfc3339(value: DateTime<Utc>) -> String {
    value.to_rfc3339()
}

fn opt_rfc3339(value: Option<DateTime<Utc>>) -> Option<String> {
    value.map(rfc3339)
}

fn parse_rfc3339(value: &str) -> Result<DateTime<Utc>, PushError> {
    DateTime::parse_from_rfc3339(value.trim())
        .map(|parsed| parsed.with_timezone(&Utc))
        .map_err(|_| store_error())
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|database_error| database_error.code())
        .is_some_and(|code| code == "23505")
}

fn row_to_application(row: &sqlx::postgres::PgRow) -> PushApplicationView {
    PushApplicationView {
        application_id: row.get("application_id"),
        app_key: row.get("app_key"),
        name: row.get("name"),
        description: row.get("description"),
        enabled: row.get("enabled"),
        created_at: rfc3339(row.get("created_at")),
        updated_at: rfc3339(row.get("updated_at")),
        version: row.get::<i64, _>("version").to_string(),
    }
}

fn row_to_environment(row: &sqlx::postgres::PgRow) -> PushEnvironmentView {
    PushEnvironmentView {
        environment: row.get("environment"),
        enabled: row.get("enabled"),
        monthly_message_quota: row.get::<i64, _>("monthly_message_quota").to_string(),
        rate_limit_per_minute: row.get::<i64, _>("rate_limit_per_minute").to_string(),
        message_retention_days: row.get::<i64, _>("message_retention_days").to_string(),
        created_at: rfc3339(row.get("created_at")),
        updated_at: rfc3339(row.get("updated_at")),
        version: row.get::<i64, _>("version").to_string(),
    }
}

fn row_to_credential(row: &sqlx::postgres::PgRow) -> PushCredentialView {
    let scopes: Value = row.get("scopes_json");
    PushCredentialView {
        credential_id: row.get("credential_id"),
        name: row.get("name"),
        kind: row.get("kind"),
        key_prefix: row.get("key_prefix"),
        scopes: serde_json::from_value(scopes).unwrap_or_default(),
        status: row.get("status"),
        last_used_at: opt_rfc3339(row.get("last_used_at")),
        revoked_at: opt_rfc3339(row.get("revoked_at")),
        created_at: rfc3339(row.get("created_at")),
        plaintext_key: None,
    }
}

fn row_to_provider_account(row: &sqlx::postgres::PgRow) -> PushProviderAccountView {
    PushProviderAccountView {
        provider_account_id: row.get("provider_account_id"),
        provider: row.get("provider"),
        name: row.get("name"),
        config: row.get("config_json"),
        has_secret: row.get::<Option<String>, _>("secret_fingerprint").is_some(),
        enabled: row.get("enabled"),
        is_default: row.get("is_default"),
        updated_at: rfc3339(row.get("updated_at")),
        created_at: rfc3339(row.get("created_at")),
        version: row.get::<i64, _>("version").to_string(),
    }
}

fn row_to_provider_secret(row: &sqlx::postgres::PgRow) -> ProviderAccountSecretRecord {
    ProviderAccountSecretRecord {
        provider_account_id: row.get("provider_account_id"),
        provider: row.get("provider"),
        config: row.get("config_json"),
        secret_ciphertext: row
            .get::<Option<String>, _>("secret_ciphertext")
            .unwrap_or_default(),
        secret_key_id: row
            .get::<Option<String>, _>("secret_key_id")
            .unwrap_or_default(),
        enabled: row.get("enabled"),
        is_default: row.get("is_default"),
    }
}

fn row_to_endpoint(row: &sqlx::postgres::PgRow) -> PushEndpointView {
    let topics: Value = row.get("topics_json");
    PushEndpointView {
        endpoint_id: row.get("endpoint_id"),
        external_user_id: row.get("external_user_id"),
        device_key: row.get("device_key"),
        platform: row.get("platform"),
        device_type: row.get("device_type"),
        provider: row.get("provider"),
        package_name: row.get("package_name"),
        locale: row.get("locale"),
        timezone: row.get("timezone"),
        app_version: row.get("app_version"),
        os_version: row.get("os_version"),
        enabled: row.get("enabled"),
        opt_in: row.get("opt_in"),
        status: row.get("status"),
        topics: serde_json::from_value(topics).unwrap_or_default(),
        last_seen_at: opt_rfc3339(row.get("last_seen_at")),
        invalidated_at: opt_rfc3339(row.get("invalidated_at")),
        created_at: rfc3339(row.get("created_at")),
        updated_at: rfc3339(row.get("updated_at")),
    }
}

fn row_to_endpoint_delivery(row: &sqlx::postgres::PgRow) -> EndpointDeliveryRecord {
    EndpointDeliveryRecord {
        endpoint_id: row.get("endpoint_id"),
        external_user_id: row.get("external_user_id"),
        platform: row.get("platform"),
        device_type: row.get("device_type"),
        provider: row.get("provider"),
        token_ciphertext: row
            .get::<Option<String>, _>("token_ciphertext")
            .unwrap_or_default(),
        token_key_id: row
            .get::<Option<String>, _>("token_key_id")
            .unwrap_or_default(),
        status: row.get("status"),
        enabled: row.get("enabled"),
        opt_in: row.get("opt_in"),
    }
}

fn row_to_template(row: &sqlx::postgres::PgRow) -> PushTemplateView {
    PushTemplateView {
        template_id: row.get("template_id"),
        template_code: row.get("template_code"),
        name: row.get("name"),
        title_template: row.get("title_template"),
        body_template: row.get("body_template"),
        default_options: row.get("default_options_json"),
        status: row.get("status"),
        created_at: rfc3339(row.get("created_at")),
        updated_at: rfc3339(row.get("updated_at")),
        version: row.get::<i64, _>("version").to_string(),
    }
}

fn row_to_message(row: &sqlx::postgres::PgRow) -> PushMessageView {
    let data: Value = row.get("data_json");
    PushMessageView {
        message_id: row.get("message_id"),
        message_key: row.get("message_key"),
        title: row.get("title"),
        body: row.get("body"),
        data: serde_json::from_value(data).unwrap_or_default(),
        options: row.get("options_json"),
        target: row.get("target_json"),
        template_code: row.get("template_code"),
        status: row.get("status"),
        total_count: row.get::<i64, _>("total_count").to_string(),
        sent_count: row.get::<i64, _>("sent_count").to_string(),
        delivered_count: row.get::<i64, _>("delivered_count").to_string(),
        failed_count: row.get::<i64, _>("failed_count").to_string(),
        opened_count: row.get::<i64, _>("opened_count").to_string(),
        failure_code: row.get("failure_code"),
        failure_message: row.get("failure_message"),
        scheduled_at: opt_rfc3339(row.get("scheduled_at")),
        started_at: opt_rfc3339(row.get("started_at")),
        completed_at: opt_rfc3339(row.get("completed_at")),
        created_by: row.get("created_by"),
        created_at: rfc3339(row.get("created_at")),
        updated_at: rfc3339(row.get("updated_at")),
        version: row.get::<i64, _>("version").to_string(),
        idempotency_key: row.get("idempotency_key"),
    }
}

fn row_to_delivery(row: &sqlx::postgres::PgRow) -> PushDeliveryView {
    PushDeliveryView {
        delivery_id: row.get("delivery_id"),
        message_id: row.get("message_id"),
        endpoint_id: row.get("endpoint_id"),
        external_user_id: row.get("external_user_id"),
        provider: row.get("provider"),
        provider_message_id: row.get("provider_message_id"),
        status: row.get("status"),
        attempt_count: i64::from(row.get::<i32, _>("attempt_count")),
        error_code: row.get("error_code"),
        error_message: row.get("error_message"),
        queued_at: rfc3339(row.get("queued_at")),
        sent_at: opt_rfc3339(row.get("sent_at")),
        delivered_at: opt_rfc3339(row.get("delivered_at")),
        opened_at: opt_rfc3339(row.get("opened_at")),
        failed_at: opt_rfc3339(row.get("failed_at")),
        created_at: rfc3339(row.get("created_at")),
        updated_at: rfc3339(row.get("updated_at")),
    }
}

const MESSAGE_COLUMNS: &str = "message_id, message_key, idempotency_key, title, body, data_json, options_json, target_json, target_type, template_code, status, total_count, sent_count, delivered_count, failed_count, opened_count, failure_code, failure_message, scheduled_at, started_at, completed_at, created_by, created_at, updated_at, version";

const MESSAGE_COLUMNS_M: &str = "m.message_id, m.message_key, m.idempotency_key, m.title, m.body, m.data_json, m.options_json, m.target_json, m.target_type, m.template_code, m.status, m.total_count, m.sent_count, m.delivered_count, m.failed_count, m.opened_count, m.failure_code, m.failure_message, m.scheduled_at, m.started_at, m.completed_at, m.created_by, m.created_at, m.updated_at, m.version";

const DELIVERY_COLUMNS: &str = "delivery_id, message_id, endpoint_id, external_user_id, provider, provider_message_id, status, attempt_count, error_code, error_message, queued_at, sent_at, delivered_at, opened_at, failed_at, created_at, updated_at";

const ENDPOINT_COLUMNS: &str = "endpoint_id, external_user_id, device_key, platform, device_type, provider, package_name, locale, timezone, app_version, os_version, enabled, opt_in, status, topics_json, last_seen_at, invalidated_at, created_at, updated_at";

#[async_trait]
impl PushStore for PostgresPushStore {
    async fn ensure_scope_active(&self, scope: &PushScope) -> Result<(), PushError> {
        let row = sqlx::query(
            "SELECT 1 FROM messaging_push_environment e \
             JOIN messaging_push_application a \
               ON a.tenant_id = e.tenant_id AND a.organization_id = e.organization_id \
              AND a.application_id = e.application_id \
             WHERE e.tenant_id = $1 AND e.organization_id = $2 \
               AND e.application_id = $3 AND e.environment = $4 \
               AND a.enabled AND e.enabled",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if row.is_none() {
            return Err(PushError::not_found(
                "application or environment is not active",
            ));
        }
        Ok(())
    }

    async fn list_applications(
        &self,
        subject: &PushAdminSubject,
        page: i64,
        page_size: i64,
        query: Option<&str>,
    ) -> Result<PushPage<PushApplicationView>, PushError> {
        let query = query.map(str::trim).filter(|value| !value.is_empty());
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_push_application \
             WHERE tenant_id = $1 AND organization_id = $2 \
               AND ($3::text IS NULL OR name LIKE $3 || '%' OR app_key LIKE $3 || '%')",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(query)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let rows = sqlx::query(
            "SELECT application_id, app_key, name, description, enabled, created_at, updated_at, version \
             FROM messaging_push_application \
             WHERE tenant_id = $1 AND organization_id = $2 \
               AND ($3::text IS NULL OR name LIKE $3 || '%' OR app_key LIKE $3 || '%') \
             ORDER BY created_at DESC, application_id \
             LIMIT $4 OFFSET $5",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(query)
        .bind(page_size)
        .bind((page - 1) * page_size)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(PushPage {
            items: rows.iter().map(row_to_application).collect(),
            page,
            page_size,
            total_items: total,
        })
    }

    async fn get_application(
        &self,
        tenant_id: i64,
        organization_id: i64,
        application_id: &str,
    ) -> Result<PushApplicationView, PushError> {
        let row = sqlx::query(
            "SELECT application_id, app_key, name, description, enabled, created_at, updated_at, version \
             FROM messaging_push_application \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3",
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(application_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?
        .ok_or_else(|| PushError::not_found("application not found"))?;
        Ok(row_to_application(&row))
    }

    async fn create_application(
        &self,
        subject: &PushAdminSubject,
        record: &NewApplicationRecord,
    ) -> Result<PushApplicationView, PushError> {
        let mut tx = self.pool.begin().await.map_err(|_| store_error())?;
        let row = sqlx::query(
            "INSERT INTO messaging_push_application \
                (tenant_id, organization_id, application_id, app_key, name, description, enabled, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, TRUE, $7) \
             RETURNING application_id, app_key, name, description, enabled, created_at, updated_at, version",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(&record.application_id)
        .bind(&record.app_key)
        .bind(&record.name)
        .bind(&record.description)
        .bind(&record.created_by)
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                PushError::conflict("application key already exists")
            } else {
                store_error()
            }
        })?;
        for environment in ["development", "test", "production"] {
            sqlx::query(
                "INSERT INTO messaging_push_environment \
                    (tenant_id, organization_id, application_id, environment, enabled) \
                 VALUES ($1, $2, $3, $4, TRUE)",
            )
            .bind(subject.tenant_id)
            .bind(subject.organization_id)
            .bind(&record.application_id)
            .bind(environment)
            .execute(&mut *tx)
            .await
            .map_err(|_| store_error())?;
        }
        tx.commit().await.map_err(|_| store_error())?;
        Ok(row_to_application(&row))
    }

    async fn update_application(
        &self,
        subject: &PushAdminSubject,
        tenant_id: i64,
        organization_id: i64,
        application_id: &str,
        patch: &ApplicationPatchRecord,
    ) -> Result<PushApplicationView, PushError> {
        let expected_version = optional_parse_version(patch.expected_version.as_deref())?;
        let row = sqlx::query(
            "UPDATE messaging_push_application \
             SET name = COALESCE($4, name), \
                 description = COALESCE($5, description), \
                 enabled = COALESCE($6, enabled), \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND ($7::bigint IS NULL OR version = $7) \
             RETURNING application_id, app_key, name, description, enabled, created_at, updated_at, version",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(application_id)
        .bind(&patch.name)
        .bind(&patch.description)
        .bind(patch.enabled)
        .bind(expected_version)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if let Some(row) = row {
            return Ok(row_to_application(&row));
        }
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM messaging_push_application \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3)",
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(application_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if exists {
            Err(PushError::conflict("application version conflict"))
        } else {
            Err(PushError::not_found("application not found"))
        }
    }

    async fn list_environments(
        &self,
        tenant_id: i64,
        organization_id: i64,
        application_id: &str,
    ) -> Result<Vec<PushEnvironmentView>, PushError> {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM messaging_push_application \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3)",
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(application_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if !exists {
            return Err(PushError::not_found("application not found"));
        }
        let rows = sqlx::query(
            "SELECT environment, enabled, monthly_message_quota, rate_limit_per_minute, \
                    message_retention_days, created_at, updated_at, version \
             FROM messaging_push_environment \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
             ORDER BY CASE environment WHEN 'development' THEN 1 WHEN 'test' THEN 2 ELSE 3 END",
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(application_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(rows.iter().map(row_to_environment).collect())
    }

    async fn update_environment(
        &self,
        _subject: &PushAdminSubject,
        scope: &PushScope,
        patch: &EnvironmentPatchRecord,
    ) -> Result<PushEnvironmentView, PushError> {
        let expected_version = optional_parse_version(patch.expected_version.as_deref())?;
        let row = sqlx::query(
            "UPDATE messaging_push_environment \
             SET enabled = COALESCE($5, enabled), \
                 monthly_message_quota = COALESCE($6, monthly_message_quota), \
                 rate_limit_per_minute = COALESCE($7, rate_limit_per_minute), \
                 message_retention_days = COALESCE($8, message_retention_days), \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 \
               AND ($9::bigint IS NULL OR version = $9) \
             RETURNING environment, enabled, monthly_message_quota, rate_limit_per_minute, \
                       message_retention_days, created_at, updated_at, version",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(patch.enabled)
        .bind(patch.monthly_message_quota)
        .bind(patch.rate_limit_per_minute)
        .bind(patch.message_retention_days)
        .bind(expected_version)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if let Some(row) = row {
            return Ok(row_to_environment(&row));
        }
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM messaging_push_environment \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4)",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if exists {
            Err(PushError::conflict("environment version conflict"))
        } else {
            Err(PushError::not_found("environment not found"))
        }
    }

    async fn list_credentials(
        &self,
        scope: &PushScope,
    ) -> Result<Vec<PushCredentialView>, PushError> {
        let rows = sqlx::query(
            "SELECT credential_id, name, kind, key_prefix, scopes_json, status, \
                    last_used_at, revoked_at, created_at \
             FROM messaging_push_credential \
             WHERE tenant_id = $1 AND organization_id = $2 \
               AND application_id = $3 AND environment = $4 \
             ORDER BY created_at DESC, credential_id",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(rows.iter().map(row_to_credential).collect())
    }

    async fn create_credential(
        &self,
        scope: &PushScope,
        record: &NewCredentialRecord,
    ) -> Result<PushCredentialView, PushError> {
        let scopes = serde_json::to_value(&record.scopes).map_err(|_| store_error())?;
        let row = sqlx::query(
            "INSERT INTO messaging_push_credential \
                (tenant_id, organization_id, application_id, environment, credential_id, \
                 name, kind, key_prefix, secret_hash, scopes_json, status, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, 'server', $7, $8, $9, 'active', $10) \
             RETURNING credential_id, name, kind, key_prefix, scopes_json, status, \
                       last_used_at, revoked_at, created_at",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(&record.credential_id)
        .bind(&record.name)
        .bind(&record.key_prefix)
        .bind(&record.secret_hash)
        .bind(scopes)
        .bind(&record.created_by)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                PushError::conflict("credential prefix collision, retry the command")
            } else {
                store_error()
            }
        })?;
        Ok(row_to_credential(&row))
    }

    async fn revoke_credential(
        &self,
        scope: &PushScope,
        credential_id: &str,
        actor_id: &str,
    ) -> Result<PushCredentialView, PushError> {
        let row = sqlx::query(
            "UPDATE messaging_push_credential \
             SET status = 'revoked', revoked_at = NOW(), revoked_by = $6 \
             WHERE tenant_id = $1 AND organization_id = $2 \
               AND application_id = $3 AND environment = $4 \
               AND credential_id = $5 AND status = 'active' \
             RETURNING credential_id, name, kind, key_prefix, scopes_json, status, \
                       last_used_at, revoked_at, created_at",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(credential_id)
        .bind(actor_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if let Some(row) = row {
            return Ok(row_to_credential(&row));
        }
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM messaging_push_credential \
             WHERE tenant_id = $1 AND organization_id = $2 \
               AND application_id = $3 AND environment = $4 AND credential_id = $5)",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(credential_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if exists {
            Err(PushError::conflict("credential is already revoked"))
        } else {
            Err(PushError::not_found("credential not found"))
        }
    }

    async fn find_active_credential_by_prefix(
        &self,
        prefix: &str,
    ) -> Result<Option<CredentialAuthRecord>, PushError> {
        let row = sqlx::query(
            "SELECT c.credential_id, c.tenant_id, c.organization_id, c.application_id, \
                    c.environment, c.scopes_json, c.secret_hash, c.status, \
                    a.enabled AS application_enabled, e.enabled AS environment_enabled \
             FROM messaging_push_credential c \
             JOIN messaging_push_application a \
               ON a.tenant_id = c.tenant_id AND a.organization_id = c.organization_id \
              AND a.application_id = c.application_id \
             JOIN messaging_push_environment e \
               ON e.tenant_id = c.tenant_id AND e.organization_id = c.organization_id \
              AND e.application_id = c.application_id AND e.environment = c.environment \
             WHERE c.key_prefix = $1",
        )
        .bind(prefix)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(row.map(|row| {
            let scopes: Value = row.get("scopes_json");
            CredentialAuthRecord {
                credential_id: row.get("credential_id"),
                tenant_id: row.get("tenant_id"),
                organization_id: row.get("organization_id"),
                application_id: row.get("application_id"),
                environment: row.get("environment"),
                scopes: serde_json::from_value(scopes).unwrap_or_default(),
                secret_hash: row.get("secret_hash"),
                status: row.get("status"),
                application_enabled: row.get("application_enabled"),
                environment_enabled: row.get("environment_enabled"),
            }
        }))
    }

    async fn touch_credential(
        &self,
        scope: &PushScope,
        credential_id: &str,
    ) -> Result<(), PushError> {
        sqlx::query(
            "UPDATE messaging_push_credential SET last_used_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 \
               AND application_id = $3 AND environment = $4 AND credential_id = $5",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(credential_id)
        .execute(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(())
    }

    async fn list_provider_accounts(
        &self,
        scope: &PushScope,
        provider: Option<&str>,
    ) -> Result<Vec<PushProviderAccountView>, PushError> {
        let rows = sqlx::query(
            "SELECT provider_account_id, provider, name, config_json, secret_fingerprint, \
                    enabled, is_default, created_at, updated_at, version \
             FROM messaging_push_provider_account \
             WHERE tenant_id = $1 AND organization_id = $2 \
               AND application_id = $3 AND environment = $4 \
               AND deleted_at IS NULL \
               AND ($5::text IS NULL OR provider = $5) \
             ORDER BY provider, is_default DESC, created_at DESC, provider_account_id",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(provider)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(rows.iter().map(row_to_provider_account).collect())
    }

    async fn get_provider_account_secret(
        &self,
        scope: &PushScope,
        provider_account_id: &str,
    ) -> Result<ProviderAccountSecretRecord, PushError> {
        let row = sqlx::query(
            "SELECT provider_account_id, provider, config_json, secret_ciphertext, \
                    secret_key_id, enabled, is_default \
             FROM messaging_push_provider_account \
             WHERE tenant_id = $1 AND organization_id = $2 \
               AND application_id = $3 AND environment = $4 \
               AND provider_account_id = $5 AND deleted_at IS NULL",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(provider_account_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?
        .ok_or_else(|| PushError::not_found("provider account not found"))?;
        Ok(row_to_provider_secret(&row))
    }

    async fn create_provider_account(
        &self,
        _subject: &PushAdminSubject,
        scope: &PushScope,
        record: &NewProviderAccountRecord,
    ) -> Result<PushProviderAccountView, PushError> {
        let mut tx = self.pool.begin().await.map_err(|_| store_error())?;
        if record.is_default {
            sqlx::query(
                "UPDATE messaging_push_provider_account SET is_default = FALSE, updated_at = NOW() \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND provider = $5 AND is_default AND deleted_at IS NULL",
            )
            .bind(scope.tenant_id)
            .bind(scope.organization_id)
            .bind(&scope.application_id)
            .bind(&scope.environment)
            .bind(&record.provider)
            .execute(&mut *tx)
            .await
            .map_err(|_| store_error())?;
        }
        let row = sqlx::query(
            "INSERT INTO messaging_push_provider_account \
                (tenant_id, organization_id, application_id, environment, provider_account_id, \
                 provider, name, config_json, secret_ciphertext, secret_key_id, secret_fingerprint, \
                 enabled, is_default, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
             RETURNING provider_account_id, provider, name, config_json, secret_fingerprint, \
                       enabled, is_default, created_at, updated_at, version",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(&record.provider_account_id)
        .bind(&record.provider)
        .bind(&record.name)
        .bind(&record.config)
        .bind(&record.secret.ciphertext)
        .bind(&record.secret.key_id)
        .bind(&record.secret.fingerprint)
        .bind(record.enabled)
        .bind(record.is_default)
        .bind(&record.created_by)
        .fetch_one(&mut *tx)
        .await
        .map_err(|_| store_error())?;
        tx.commit().await.map_err(|_| store_error())?;
        Ok(row_to_provider_account(&row))
    }

    async fn update_provider_account(
        &self,
        _subject: &PushAdminSubject,
        scope: &PushScope,
        provider_account_id: &str,
        record: &UpdateProviderAccountRecord,
    ) -> Result<PushProviderAccountView, PushError> {
        let expected_version = parse_version(&record.expected_version)?;
        let mut tx = self.pool.begin().await.map_err(|_| store_error())?;
        let provider = sqlx::query_scalar::<_, String>(
            "SELECT provider FROM messaging_push_provider_account \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND provider_account_id = $5 AND deleted_at IS NULL",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(provider_account_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|_| store_error())?
        .ok_or_else(|| PushError::not_found("provider account not found"))?;
        if record.is_default {
            sqlx::query(
                "UPDATE messaging_push_provider_account SET is_default = FALSE, updated_at = NOW() \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND provider = $5 AND is_default AND deleted_at IS NULL \
                   AND provider_account_id <> $6",
            )
            .bind(scope.tenant_id)
            .bind(scope.organization_id)
            .bind(&scope.application_id)
            .bind(&scope.environment)
            .bind(&provider)
            .bind(provider_account_id)
            .execute(&mut *tx)
            .await
            .map_err(|_| store_error())?;
        }
        let row = sqlx::query(
            "UPDATE messaging_push_provider_account \
             SET name = $6, config_json = $7, \
                 secret_ciphertext = COALESCE($8, secret_ciphertext), \
                 secret_key_id = COALESCE($9, secret_key_id), \
                 secret_fingerprint = COALESCE($10, secret_fingerprint), \
                 enabled = $11, is_default = $12, updated_by = $13, \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND provider_account_id = $5 AND deleted_at IS NULL \
               AND version = $14 \
             RETURNING provider_account_id, provider, name, config_json, secret_fingerprint, \
                       enabled, is_default, created_at, updated_at, version",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(provider_account_id)
        .bind(&record.name)
        .bind(&record.config)
        .bind(
            record
                .secret
                .as_ref()
                .map(|secret| secret.ciphertext.as_str()),
        )
        .bind(record.secret.as_ref().map(|secret| secret.key_id.as_str()))
        .bind(
            record
                .secret
                .as_ref()
                .map(|secret| secret.fingerprint.as_str()),
        )
        .bind(record.enabled)
        .bind(record.is_default)
        .bind(&record.updated_by)
        .bind(expected_version)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|_| store_error())?;
        let Some(row) = row else {
            return Err(PushError::conflict("provider account version conflict"));
        };
        tx.commit().await.map_err(|_| store_error())?;
        Ok(row_to_provider_account(&row))
    }

    async fn delete_provider_account(
        &self,
        _subject: &PushAdminSubject,
        scope: &PushScope,
        provider_account_id: &str,
    ) -> Result<(), PushError> {
        let result = sqlx::query(
            "UPDATE messaging_push_provider_account \
             SET deleted_at = NOW(), enabled = FALSE, is_default = FALSE, \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND provider_account_id = $5 AND deleted_at IS NULL",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(provider_account_id)
        .execute(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if result.rows_affected() == 0 {
            return Err(PushError::not_found("provider account not found"));
        }
        Ok(())
    }

    async fn find_provider_account_for_delivery(
        &self,
        scope: &PushScope,
        provider: &str,
    ) -> Result<Option<ProviderAccountSecretRecord>, PushError> {
        let row = sqlx::query(
            "SELECT provider_account_id, provider, config_json, secret_ciphertext, \
                    secret_key_id, enabled, is_default \
             FROM messaging_push_provider_account \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND provider = $5 AND enabled AND deleted_at IS NULL \
             ORDER BY is_default DESC, created_at ASC, provider_account_id \
             LIMIT 1",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(provider)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(row.as_ref().map(row_to_provider_secret))
    }

    async fn upsert_endpoint(
        &self,
        scope: &PushScope,
        record: &NewEndpointRecord,
    ) -> Result<PushEndpointView, PushError> {
        let topics = serde_json::to_value(&record.topics).map_err(|_| store_error())?;
        let mut tx = self.pool.begin().await.map_err(|_| store_error())?;
        let existing = if let Some(existing_id) = &record.existing_endpoint_id {
            sqlx::query(
                "SELECT endpoint_id, external_user_id FROM messaging_push_endpoint \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND endpoint_id = $5",
            )
            .bind(scope.tenant_id)
            .bind(scope.organization_id)
            .bind(&scope.application_id)
            .bind(&scope.environment)
            .bind(existing_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|_| store_error())?
        } else {
            sqlx::query(
                "SELECT endpoint_id, external_user_id FROM messaging_push_endpoint \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND device_key = $5",
            )
            .bind(scope.tenant_id)
            .bind(scope.organization_id)
            .bind(&scope.application_id)
            .bind(&scope.environment)
            .bind(&record.device_key)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|_| store_error())?
        };
        let row = if let Some(existing) = existing {
            let endpoint_id: String = existing.get("endpoint_id");
            let existing_user: String = existing.get("external_user_id");
            if existing_user != record.external_user_id {
                return Err(PushError::conflict(
                    "deviceKey is already registered to another user",
                ));
            }
            sqlx::query(safe_sql!(
                "UPDATE messaging_push_endpoint \
                 SET device_key = $6, platform = $7, device_type = $8, provider = $9, \
                     token_hash = $10, token_ciphertext = $11, token_key_id = $12, \
                     package_name = $13, locale = $14, timezone = $15, app_version = $16, \
                     os_version = $17, enabled = $18, opt_in = $19, status = 'active', \
                     topics_json = $20, metadata_json = $21, last_seen_at = NOW(), \
                     invalidated_at = NULL, updated_at = NOW(), version = version + 1 \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND endpoint_id = $5 \
                 RETURNING {ENDPOINT_COLUMNS}"
            ))
            .bind(scope.tenant_id)
            .bind(scope.organization_id)
            .bind(&scope.application_id)
            .bind(&scope.environment)
            .bind(&endpoint_id)
            .bind(&record.device_key)
            .bind(&record.platform)
            .bind(&record.device_type)
            .bind(&record.provider)
            .bind(&record.token_hash)
            .bind(&record.token_secret.ciphertext)
            .bind(&record.token_secret.key_id)
            .bind(&record.package_name)
            .bind(&record.locale)
            .bind(&record.timezone)
            .bind(&record.app_version)
            .bind(&record.os_version)
            .bind(record.enabled)
            .bind(record.opt_in)
            .bind(&topics)
            .bind(&record.metadata)
            .fetch_one(&mut *tx)
            .await
            .map_err(map_endpoint_error)?
        } else {
            sqlx::query(safe_sql!(
                "INSERT INTO messaging_push_endpoint \
                    (tenant_id, organization_id, application_id, environment, endpoint_id, \
                     external_user_id, device_key, platform, device_type, provider, token_hash, \
                     token_ciphertext, token_key_id, package_name, locale, timezone, app_version, \
                     os_version, enabled, opt_in, status, topics_json, metadata_json, last_seen_at) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, \
                         $16, $17, $18, $19, $20, 'active', $21, $22, NOW()) \
                 RETURNING {ENDPOINT_COLUMNS}"
            ))
            .bind(scope.tenant_id)
            .bind(scope.organization_id)
            .bind(&scope.application_id)
            .bind(&scope.environment)
            .bind(&record.endpoint_id)
            .bind(&record.external_user_id)
            .bind(&record.device_key)
            .bind(&record.platform)
            .bind(&record.device_type)
            .bind(&record.provider)
            .bind(&record.token_hash)
            .bind(&record.token_secret.ciphertext)
            .bind(&record.token_secret.key_id)
            .bind(&record.package_name)
            .bind(&record.locale)
            .bind(&record.timezone)
            .bind(&record.app_version)
            .bind(&record.os_version)
            .bind(record.enabled)
            .bind(record.opt_in)
            .bind(&topics)
            .bind(&record.metadata)
            .fetch_one(&mut *tx)
            .await
            .map_err(map_endpoint_error)?
        };
        tx.commit().await.map_err(|_| store_error())?;
        Ok(row_to_endpoint(&row))
    }

    async fn update_endpoint(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
        patch: &EndpointPatchRecord,
    ) -> Result<PushEndpointView, PushError> {
        let topics = patch
            .topics
            .as_ref()
            .map(serde_json::to_value)
            .transpose()
            .map_err(|_| store_error())?;
        let row = sqlx::query(safe_sql!(
            "UPDATE messaging_push_endpoint \
             SET token_hash = COALESCE($6, token_hash), \
                 token_ciphertext = COALESCE($7, token_ciphertext), \
                 token_key_id = COALESCE($8, token_key_id), \
                 enabled = COALESCE($9, enabled), opt_in = COALESCE($10, opt_in), \
                 topics_json = COALESCE($11, topics_json), \
                 locale = COALESCE($12, locale), timezone = COALESCE($13, timezone), \
                 app_version = COALESCE($14, app_version), os_version = COALESCE($15, os_version), \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND endpoint_id = $5 \
             RETURNING {ENDPOINT_COLUMNS}"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(endpoint_id)
        .bind(patch.token.as_ref().map(|(hash, _)| hash.as_str()))
        .bind(
            patch
                .token
                .as_ref()
                .map(|(_, secret)| secret.ciphertext.as_str()),
        )
        .bind(
            patch
                .token
                .as_ref()
                .map(|(_, secret)| secret.key_id.as_str()),
        )
        .bind(patch.enabled)
        .bind(patch.opt_in)
        .bind(&topics)
        .bind(&patch.locale)
        .bind(&patch.timezone)
        .bind(&patch.app_version)
        .bind(&patch.os_version)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_endpoint_error)?
        .ok_or_else(|| PushError::not_found("endpoint not found"))?;
        Ok(row_to_endpoint(&row))
    }

    async fn get_endpoint(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
    ) -> Result<PushEndpointView, PushError> {
        let row = sqlx::query(safe_sql!(
            "SELECT {ENDPOINT_COLUMNS} FROM messaging_push_endpoint \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND endpoint_id = $5"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(endpoint_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?
        .ok_or_else(|| PushError::not_found("endpoint not found"))?;
        Ok(row_to_endpoint(&row))
    }

    async fn list_endpoints(
        &self,
        scope: &PushScope,
        page: i64,
        page_size: i64,
        filter: &EndpointFilter,
    ) -> Result<PushPage<PushEndpointView>, PushError> {
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_push_endpoint \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 \
               AND ($5::text IS NULL OR external_user_id = $5) \
               AND ($6::text IS NULL OR platform = $6) \
               AND ($7::text IS NULL OR provider = $7) \
               AND ($8::text IS NULL OR status = $8)",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(filter.external_user_id.as_deref())
        .bind(filter.platform.as_deref())
        .bind(filter.provider.as_deref())
        .bind(filter.status.as_deref())
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let rows = sqlx::query(safe_sql!(
            "SELECT {ENDPOINT_COLUMNS} FROM messaging_push_endpoint \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 \
               AND ($5::text IS NULL OR external_user_id = $5) \
               AND ($6::text IS NULL OR platform = $6) \
               AND ($7::text IS NULL OR provider = $7) \
               AND ($8::text IS NULL OR status = $8) \
             ORDER BY updated_at DESC, endpoint_id \
             LIMIT $9 OFFSET $10"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(filter.external_user_id.as_deref())
        .bind(filter.platform.as_deref())
        .bind(filter.provider.as_deref())
        .bind(filter.status.as_deref())
        .bind(page_size)
        .bind((page - 1) * page_size)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(PushPage {
            items: rows.iter().map(row_to_endpoint).collect(),
            page,
            page_size,
            total_items: total,
        })
    }

    async fn unregister_endpoint(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
        external_user_id: Option<&str>,
    ) -> Result<(), PushError> {
        let result = sqlx::query(
            "UPDATE messaging_push_endpoint \
             SET status = 'unregistered', enabled = FALSE, opt_in = FALSE, \
                 invalidated_at = COALESCE(invalidated_at, NOW()), \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND endpoint_id = $5 \
               AND ($6::text IS NULL OR external_user_id = $6)",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(endpoint_id)
        .bind(external_user_id)
        .execute(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if result.rows_affected() == 0 {
            return Err(PushError::not_found("endpoint not found"));
        }
        Ok(())
    }

    async fn invalidate_endpoint(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
    ) -> Result<(), PushError> {
        sqlx::query(
            "UPDATE messaging_push_endpoint \
             SET status = 'invalidated', enabled = FALSE, \
                 invalidated_at = COALESCE(invalidated_at, NOW()), \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND endpoint_id = $5 AND status = 'active'",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(endpoint_id)
        .execute(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(())
    }

    async fn resolve_endpoints(
        &self,
        scope: &PushScope,
        target: &PushTargetSpec,
        limit: i64,
    ) -> Result<Vec<EndpointDeliveryRecord>, PushError> {
        let base = "SELECT endpoint_id, external_user_id, platform, device_type, provider, token_ciphertext, token_key_id, status, enabled, opt_in \
                    FROM messaging_push_endpoint \
                    WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                      AND environment = $4 AND status = 'active' AND enabled AND opt_in \
                      AND token_ciphertext IS NOT NULL AND token_ciphertext <> ''";
        let rows = match target {
            PushTargetSpec::All => {
                sqlx::query(safe_sql!("{base} ORDER BY created_at, endpoint_id LIMIT $5"))
                    .bind(scope.tenant_id)
                    .bind(scope.organization_id)
                    .bind(&scope.application_id)
                    .bind(&scope.environment)
                    .bind(limit)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(|_| store_error())?
            }
            PushTargetSpec::User { value } => {
                sqlx::query(safe_sql!("{base} AND external_user_id = $5 ORDER BY created_at, endpoint_id LIMIT $6"))
                    .bind(scope.tenant_id)
                    .bind(scope.organization_id)
                    .bind(&scope.application_id)
                    .bind(&scope.environment)
                    .bind(value)
                    .bind(limit)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(|_| store_error())?
            }
            PushTargetSpec::Users { values } => {
                sqlx::query(safe_sql!("{base} AND external_user_id = ANY($5) ORDER BY created_at, endpoint_id LIMIT $6"))
                    .bind(scope.tenant_id)
                    .bind(scope.organization_id)
                    .bind(&scope.application_id)
                    .bind(&scope.environment)
                    .bind(values)
                    .bind(limit)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(|_| store_error())?
            }
            PushTargetSpec::Topic { value } => {
                let topic_array = serde_json::to_value(vec![value]).map_err(|_| store_error())?;
                sqlx::query(safe_sql!("{base} AND topics_json @> $5 ORDER BY created_at, endpoint_id LIMIT $6"))
                    .bind(scope.tenant_id)
                    .bind(scope.organization_id)
                    .bind(&scope.application_id)
                    .bind(&scope.environment)
                    .bind(topic_array)
                    .bind(limit)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(|_| store_error())?
            }
            PushTargetSpec::Device { value } => {
                sqlx::query(safe_sql!("{base} AND (endpoint_id = $5 OR device_key = $5) ORDER BY created_at, endpoint_id LIMIT $6"))
                    .bind(scope.tenant_id)
                    .bind(scope.organization_id)
                    .bind(&scope.application_id)
                    .bind(&scope.environment)
                    .bind(value)
                    .bind(limit)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(|_| store_error())?
            }
            PushTargetSpec::Devices { values } => {
                sqlx::query(safe_sql!("{base} AND (endpoint_id = ANY($5) OR device_key = ANY($5)) ORDER BY created_at, endpoint_id LIMIT $6"))
                    .bind(scope.tenant_id)
                    .bind(scope.organization_id)
                    .bind(&scope.application_id)
                    .bind(&scope.environment)
                    .bind(values)
                    .bind(limit)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(|_| store_error())?
            }
        };
        Ok(rows.iter().map(row_to_endpoint_delivery).collect())
    }

    async fn get_endpoint_delivery(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
    ) -> Result<EndpointDeliveryRecord, PushError> {
        let row = sqlx::query(
            "SELECT endpoint_id, external_user_id, platform, device_type, provider, token_ciphertext, token_key_id, status, enabled, opt_in \
             FROM messaging_push_endpoint \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND endpoint_id = $5",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(endpoint_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?
        .ok_or_else(|| PushError::not_found("endpoint not found"))?;
        Ok(row_to_endpoint_delivery(&row))
    }

    async fn list_templates(
        &self,
        scope: &PushScope,
        page: i64,
        page_size: i64,
        query: Option<&str>,
    ) -> Result<PushPage<PushTemplateView>, PushError> {
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_push_template \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND deleted_at IS NULL \
               AND ($5::text IS NULL OR template_code LIKE $5 || '%' OR name LIKE $5 || '%')",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(query)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let rows = sqlx::query(
            "SELECT template_id, template_code, name, title_template, body_template, \
                    default_options_json, status, created_at, updated_at, version \
             FROM messaging_push_template \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND deleted_at IS NULL \
               AND ($5::text IS NULL OR template_code LIKE $5 || '%' OR name LIKE $5 || '%') \
             ORDER BY updated_at DESC, template_id LIMIT $6 OFFSET $7",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(query)
        .bind(page_size)
        .bind((page - 1) * page_size)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(PushPage {
            items: rows.iter().map(row_to_template).collect(),
            page,
            page_size,
            total_items: total,
        })
    }

    async fn get_template_by_code(
        &self,
        scope: &PushScope,
        template_code: &str,
    ) -> Result<PushTemplateView, PushError> {
        let row = sqlx::query(
            "SELECT template_id, template_code, name, title_template, body_template, \
                    default_options_json, status, created_at, updated_at, version \
             FROM messaging_push_template \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND template_code = $5 AND deleted_at IS NULL",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(template_code)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?
        .ok_or_else(|| PushError::not_found("template not found"))?;
        Ok(row_to_template(&row))
    }

    async fn create_template(
        &self,
        scope: &PushScope,
        record: &NewTemplateRecord,
    ) -> Result<PushTemplateView, PushError> {
        let row = sqlx::query(
            "INSERT INTO messaging_push_template \
                (tenant_id, organization_id, application_id, environment, template_id, \
                 template_code, name, title_template, body_template, default_options_json, \
                 status, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
             RETURNING template_id, template_code, name, title_template, body_template, \
                       default_options_json, status, created_at, updated_at, version",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(&record.template_id)
        .bind(&record.template_code)
        .bind(&record.name)
        .bind(&record.title_template)
        .bind(&record.body_template)
        .bind(&record.default_options)
        .bind(&record.status)
        .bind(&record.created_by)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                PushError::conflict("templateCode already exists in this scope")
            } else {
                store_error()
            }
        })?;
        Ok(row_to_template(&row))
    }

    async fn update_template(
        &self,
        scope: &PushScope,
        template_id: &str,
        record: &UpdateTemplateRecord,
    ) -> Result<PushTemplateView, PushError> {
        let expected_version = parse_version(&record.expected_version)?;
        let row = sqlx::query(
            "UPDATE messaging_push_template \
             SET name = $6, title_template = $7, body_template = $8, default_options_json = $9, \
                 status = $10, updated_by = $11, \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND template_id = $5 AND deleted_at IS NULL \
               AND version = $12 \
             RETURNING template_id, template_code, name, title_template, body_template, \
                       default_options_json, status, created_at, updated_at, version",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(template_id)
        .bind(&record.name)
        .bind(&record.title_template)
        .bind(&record.body_template)
        .bind(&record.default_options)
        .bind(&record.status)
        .bind(&record.updated_by)
        .bind(expected_version)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if let Some(row) = row {
            return Ok(row_to_template(&row));
        }
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM messaging_push_template \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND template_id = $5 AND deleted_at IS NULL)",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(template_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if exists {
            Err(PushError::conflict("template version conflict"))
        } else {
            Err(PushError::not_found("template not found"))
        }
    }

    async fn delete_template(&self, scope: &PushScope, template_id: &str) -> Result<(), PushError> {
        let result = sqlx::query(
            "UPDATE messaging_push_template \
             SET deleted_at = NOW(), status = 'disabled', updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND template_id = $5 AND deleted_at IS NULL",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(template_id)
        .execute(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if result.rows_affected() == 0 {
            return Err(PushError::not_found("template not found"));
        }
        Ok(())
    }

    async fn get_message(
        &self,
        scope: &PushScope,
        message_id: &str,
    ) -> Result<PushMessageView, PushError> {
        let row = sqlx::query(safe_sql!(
            "SELECT {MESSAGE_COLUMNS} FROM messaging_push_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND message_id = $5"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(message_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?
        .ok_or_else(|| PushError::not_found("message not found"))?;
        Ok(row_to_message(&row))
    }

    async fn get_message_by_idempotency(
        &self,
        scope: &PushScope,
        idempotency_key: &str,
    ) -> Result<Option<PushMessageView>, PushError> {
        let row = sqlx::query(safe_sql!(
            "SELECT {MESSAGE_COLUMNS} FROM messaging_push_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND idempotency_key = $5"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(idempotency_key)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(row.as_ref().map(row_to_message))
    }

    async fn list_messages(
        &self,
        scope: &PushScope,
        page: i64,
        page_size: i64,
        filter: &MessageFilter,
    ) -> Result<PushPage<PushMessageView>, PushError> {
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_push_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 \
               AND ($5::text IS NULL OR status = $5) \
               AND ($6::text IS NULL OR target_type = $6)",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(filter.status.as_deref())
        .bind(filter.target_type.as_deref())
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let rows = sqlx::query(safe_sql!(
            "SELECT {MESSAGE_COLUMNS} FROM messaging_push_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 \
               AND ($5::text IS NULL OR status = $5) \
               AND ($6::text IS NULL OR target_type = $6) \
             ORDER BY created_at DESC, message_id LIMIT $7 OFFSET $8"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(filter.status.as_deref())
        .bind(filter.target_type.as_deref())
        .bind(page_size)
        .bind((page - 1) * page_size)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(PushPage {
            items: rows.iter().map(row_to_message).collect(),
            page,
            page_size,
            total_items: total,
        })
    }

    async fn create_message(
        &self,
        scope: &PushScope,
        record: &NewMessageRecord,
        deliveries: &[NewDeliveryRecord],
    ) -> Result<PushMessageView, PushError> {
        let data = serde_json::to_value(&record.data).map_err(|_| store_error())?;
        let scheduled_at = record
            .scheduled_at
            .as_deref()
            .map(parse_rfc3339)
            .transpose()?;
        let mut tx = self.pool.begin().await.map_err(|_| store_error())?;
        consume_rate_limit(&mut tx, scope).await?;
        let total_count = i64::try_from(deliveries.len()).unwrap_or(i64::MAX);
        let row = sqlx::query(safe_sql!(
            "INSERT INTO messaging_push_message \
                (tenant_id, organization_id, application_id, environment, message_id, \
                 message_key, idempotency_key, source, title, body, data_json, options_json, \
                 target_type, target_json, template_code, status, total_count, \
                 failure_code, failure_message, scheduled_at, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, \
                     $18, $19, $20, $21) \
             RETURNING {MESSAGE_COLUMNS}"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(&record.message_id)
        .bind(&record.message_key)
        .bind(&record.idempotency_key)
        .bind(&record.source)
        .bind(&record.title)
        .bind(&record.body)
        .bind(data)
        .bind(&record.options)
        .bind(&record.target_type)
        .bind(&record.target)
        .bind(&record.template_code)
        .bind(&record.status)
        .bind(total_count)
        .bind(&record.failure_code)
        .bind(&record.failure_message)
        .bind(scheduled_at)
        .bind(&record.created_by)
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                PushError::conflict("message idempotency key conflict")
            } else {
                store_error()
            }
        })?;
        if !deliveries.is_empty() {
            let delivery_ids: Vec<String> =
                deliveries.iter().map(|d| d.delivery_id.clone()).collect();
            let endpoint_ids: Vec<String> =
                deliveries.iter().map(|d| d.endpoint_id.clone()).collect();
            let external_users: Vec<String> = deliveries
                .iter()
                .map(|d| d.external_user_id.clone())
                .collect();
            let providers: Vec<String> = deliveries.iter().map(|d| d.provider.clone()).collect();
            let lock_owner = format!("inline:{}", record.message_id);
            sqlx::query(
                "INSERT INTO messaging_push_delivery \
                    (tenant_id, organization_id, application_id, environment, delivery_id, \
                     message_id, endpoint_id, external_user_id, provider, status, queued_at, \
                     locked_until, lock_owner, created_at, updated_at) \
                 SELECT $1, $2, $3, $4, d.delivery_id, $5, d.endpoint_id, d.external_user_id, \
                        d.provider, 'sending', NOW(), NOW() + interval '120 seconds', $10, NOW(), NOW() \
                 FROM UNNEST($6::text[], $7::text[], $8::text[], $9::text[]) \
                      AS d(delivery_id, endpoint_id, external_user_id, provider)",
            )
            .bind(scope.tenant_id)
            .bind(scope.organization_id)
            .bind(&scope.application_id)
            .bind(&scope.environment)
            .bind(&record.message_id)
            .bind(delivery_ids)
            .bind(endpoint_ids)
            .bind(external_users)
            .bind(providers)
            .bind(lock_owner)
            .execute(&mut *tx)
            .await
            .map_err(|_| store_error())?;
        }
        consume_message_quota(&mut tx, scope).await?;
        tx.commit().await.map_err(|_| store_error())?;
        Ok(row_to_message(&row))
    }

    async fn claim_due_messages(
        &self,
        limit: i64,
        lock_owner: &str,
    ) -> Result<Vec<ScheduledMessageRecord>, PushError> {
        let rows = sqlx::query(safe_sql!(
            "WITH due AS ( \
                 SELECT tenant_id, organization_id, application_id, environment, message_id \
                 FROM messaging_push_message \
                 WHERE ((status = 'scheduled' AND scheduled_at IS NOT NULL \
                         AND scheduled_at <= NOW()) \
                        OR status = 'sending') \
                   AND (locked_until IS NULL OR locked_until < NOW()) \
                 ORDER BY scheduled_at, message_id \
                 LIMIT $1 \
                 FOR UPDATE SKIP LOCKED \
             ) \
             UPDATE messaging_push_message m \
             SET status = 'sending', locked_until = NOW() + interval '120 seconds', \
                 lock_owner = $2, started_at = COALESCE(m.started_at, NOW()), \
                 updated_at = NOW(), version = m.version + 1 \
             FROM due \
             WHERE m.tenant_id = due.tenant_id AND m.organization_id = due.organization_id \
               AND m.application_id = due.application_id AND m.environment = due.environment \
               AND m.message_id = due.message_id \
             RETURNING {MESSAGE_COLUMNS_M}"
        ))
        .bind(limit)
        .bind(lock_owner)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(rows
            .iter()
            .map(|row| ScheduledMessageRecord {
                scope: PushScope {
                    tenant_id: row.get("tenant_id"),
                    organization_id: row.get("organization_id"),
                    application_id: row.get("application_id"),
                    environment: row.get("environment"),
                },
                message: row_to_message(row),
            })
            .collect())
    }

    async fn enqueue_message_deliveries(
        &self,
        scope: &PushScope,
        message_id: &str,
        deliveries: &[NewDeliveryRecord],
    ) -> Result<PushMessageView, PushError> {
        let mut tx = self.pool.begin().await.map_err(|_| store_error())?;
        let current_status: Option<String> = sqlx::query_scalar(
            "SELECT status FROM messaging_push_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND message_id = $5 \
             FOR UPDATE",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(scope.environment.as_str())
        .bind(message_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|_| store_error())?;
        let Some(current_status) = current_status else {
            return Err(PushError::not_found("message not found"));
        };
        if current_status != "sending" {
            return Err(PushError::conflict(
                "message is no longer owned by the dispatch worker",
            ));
        }
        let total_count = i64::try_from(deliveries.len()).unwrap_or(i64::MAX);
        if deliveries.is_empty() {
            let row = sqlx::query(safe_sql!(
                "UPDATE messaging_push_message \
                 SET status = 'failed', failure_code = 'no_active_targets', \
                     failure_message = 'no active endpoint matches the target', \
                     total_count = 0, locked_until = NULL, lock_owner = NULL, \
                     completed_at = COALESCE(completed_at, NOW()), updated_at = NOW(), \
                     version = version + 1 \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND message_id = $5 \
                 RETURNING {MESSAGE_COLUMNS}"
            ))
            .bind(scope.tenant_id)
            .bind(scope.organization_id)
            .bind(&scope.application_id)
            .bind(&scope.environment)
            .bind(message_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|_| store_error())?;
            tx.commit().await.map_err(|_| store_error())?;
            return Ok(row_to_message(&row));
        }
        let delivery_ids: Vec<String> = deliveries.iter().map(|d| d.delivery_id.clone()).collect();
        let endpoint_ids: Vec<String> = deliveries.iter().map(|d| d.endpoint_id.clone()).collect();
        let external_users: Vec<String> = deliveries
            .iter()
            .map(|d| d.external_user_id.clone())
            .collect();
        let providers: Vec<String> = deliveries.iter().map(|d| d.provider.clone()).collect();
        sqlx::query(
            "INSERT INTO messaging_push_delivery \
                (tenant_id, organization_id, application_id, environment, delivery_id, \
                 message_id, endpoint_id, external_user_id, provider, status, queued_at, \
                 created_at, updated_at) \
             SELECT $1, $2, $3, $4, d.delivery_id, $5, d.endpoint_id, d.external_user_id, \
                    d.provider, 'queued', NOW(), NOW(), NOW() \
             FROM UNNEST($6::text[], $7::text[], $8::text[], $9::text[]) \
                  AS d(delivery_id, endpoint_id, external_user_id, provider)",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(message_id)
        .bind(delivery_ids)
        .bind(endpoint_ids)
        .bind(external_users)
        .bind(providers)
        .execute(&mut *tx)
        .await
        .map_err(|_| store_error())?;
        let row = sqlx::query(safe_sql!(
            "UPDATE messaging_push_message \
             SET status = 'queued', total_count = $6, locked_until = NULL, lock_owner = NULL, \
                 failure_code = NULL, failure_message = NULL, \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND message_id = $5 \
             RETURNING {MESSAGE_COLUMNS}"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(message_id)
        .bind(total_count)
        .fetch_one(&mut *tx)
        .await
        .map_err(|_| store_error())?;
        tx.commit().await.map_err(|_| store_error())?;
        Ok(row_to_message(&row))
    }

    async fn fail_message(
        &self,
        scope: &PushScope,
        message_id: &str,
        failure_code: &str,
        failure_message: &str,
    ) -> Result<PushMessageView, PushError> {
        let row = sqlx::query(safe_sql!(
            "UPDATE messaging_push_message \
             SET status = 'failed', failure_code = $6, failure_message = $7, \
                 total_count = 0, locked_until = NULL, lock_owner = NULL, \
                 started_at = COALESCE(started_at, NOW()), \
                 completed_at = COALESCE(completed_at, NOW()), \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND message_id = $5 \
               AND status IN ('scheduled', 'sending', 'queued') \
             RETURNING {MESSAGE_COLUMNS}"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(message_id)
        .bind(failure_code)
        .bind(failure_message)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if let Some(row) = row {
            return Ok(row_to_message(&row));
        }
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM messaging_push_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND message_id = $5)",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(message_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if exists {
            Err(PushError::conflict(
                "message is already complete and cannot be failed",
            ))
        } else {
            Err(PushError::not_found("message not found"))
        }
    }

    async fn claim_due_deliveries(
        &self,
        limit: i64,
        lock_owner: &str,
    ) -> Result<Vec<DueDeliveryRecord>, PushError> {
        let rows = sqlx::query(
            "WITH due AS ( \
                 SELECT d.tenant_id, d.organization_id, d.application_id, d.environment, \
                        d.delivery_id \
                 FROM messaging_push_delivery d \
                 JOIN messaging_push_message m \
                   ON m.tenant_id = d.tenant_id AND m.organization_id = d.organization_id \
                  AND m.application_id = d.application_id AND m.environment = d.environment \
                  AND m.message_id = d.message_id \
                 WHERE d.status IN ('queued', 'sending') \
                   AND m.status IN ('accepted', 'queued', 'sending') \
                   AND (d.next_attempt_at IS NULL OR d.next_attempt_at <= NOW()) \
                   AND (d.locked_until IS NULL OR d.locked_until < NOW()) \
                 ORDER BY COALESCE(d.next_attempt_at, d.queued_at), d.delivery_id \
                 LIMIT $1 \
                 FOR UPDATE OF d SKIP LOCKED \
             ) \
             UPDATE messaging_push_delivery d \
             SET status = 'sending', locked_until = NOW() + interval '120 seconds', \
                 lock_owner = $2, updated_at = NOW(), version = d.version + 1 \
             FROM due, messaging_push_message m, messaging_push_endpoint e \
             WHERE d.tenant_id = due.tenant_id AND d.organization_id = due.organization_id \
               AND d.application_id = due.application_id AND d.environment = due.environment \
               AND d.delivery_id = due.delivery_id \
               AND m.tenant_id = d.tenant_id AND m.organization_id = d.organization_id \
               AND m.application_id = d.application_id AND m.environment = d.environment \
               AND m.message_id = d.message_id \
               AND e.tenant_id = d.tenant_id AND e.organization_id = d.organization_id \
               AND e.application_id = d.application_id AND e.environment = d.environment \
               AND e.endpoint_id = d.endpoint_id \
             RETURNING d.tenant_id AS tenant_id, d.organization_id AS organization_id, \
                       d.application_id AS application_id, d.environment AS environment, \
                       d.delivery_id AS delivery_id, d.message_id AS message_id, \
                       d.provider AS provider, d.attempt_count AS attempt_count, \
                       e.endpoint_id AS endpoint_id, e.external_user_id AS external_user_id, \
                       e.platform AS platform, e.device_type AS device_type, \
                       e.provider AS endpoint_provider, \
                       e.token_ciphertext AS token_ciphertext, e.token_key_id AS token_key_id, \
                       e.status AS endpoint_status, e.enabled AS endpoint_enabled, \
                       e.opt_in AS endpoint_opt_in, \
                       m.title AS title, m.body AS body, \
                       m.data_json AS data_json, m.options_json AS options_json",
        )
        .bind(limit)
        .bind(lock_owner)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        rows.iter()
            .map(|row| {
                let data: Value = row.get("data_json");
                let data = serde_json::from_value(data).map_err(|_| store_error())?;
                Ok(DueDeliveryRecord {
                    scope: PushScope {
                        tenant_id: row.get("tenant_id"),
                        organization_id: row.get("organization_id"),
                        application_id: row.get("application_id"),
                        environment: row.get("environment"),
                    },
                    delivery_id: row.get("delivery_id"),
                    message_id: row.get("message_id"),
                    provider: row.get("provider"),
                    attempt_count: i64::from(row.get::<i32, _>("attempt_count")),
                    endpoint: EndpointDeliveryRecord {
                        endpoint_id: row.get("endpoint_id"),
                        external_user_id: row.get("external_user_id"),
                        platform: row.get("platform"),
                        device_type: row.get("device_type"),
                        provider: row.get("endpoint_provider"),
                        token_ciphertext: row
                            .get::<Option<String>, _>("token_ciphertext")
                            .unwrap_or_default(),
                        token_key_id: row
                            .get::<Option<String>, _>("token_key_id")
                            .unwrap_or_default(),
                        status: row.get("endpoint_status"),
                        enabled: row.get("endpoint_enabled"),
                        opt_in: row.get("endpoint_opt_in"),
                    },
                    title: row.get("title"),
                    body: row.get("body"),
                    data,
                    options: row.get("options_json"),
                })
            })
            .collect()
    }

    async fn list_deliveries(
        &self,
        scope: &PushScope,
        message_id: &str,
        page: i64,
        page_size: i64,
    ) -> Result<PushPage<PushDeliveryView>, PushError> {
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM messaging_push_delivery \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND message_id = $5",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(message_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let rows = sqlx::query(safe_sql!(
            "SELECT {DELIVERY_COLUMNS} FROM messaging_push_delivery \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND message_id = $5 \
             ORDER BY created_at, delivery_id LIMIT $6 OFFSET $7"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(message_id)
        .bind(page_size)
        .bind((page - 1) * page_size)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        if total == 0 {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM messaging_push_message \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND message_id = $5)",
            )
            .bind(scope.tenant_id)
            .bind(scope.organization_id)
            .bind(&scope.application_id)
            .bind(&scope.environment)
            .bind(message_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|_| store_error())?;
            if !exists {
                return Err(PushError::not_found("message not found"));
            }
        }
        Ok(PushPage {
            items: rows.iter().map(row_to_delivery).collect(),
            page,
            page_size,
            total_items: total,
        })
    }

    async fn apply_delivery_result(
        &self,
        scope: &PushScope,
        result: &DeliveryResultRecord,
    ) -> Result<(), PushError> {
        let status = result.status.as_str();
        let next_attempt_at = result
            .next_attempt_at
            .as_deref()
            .map(parse_rfc3339)
            .transpose()?;
        sqlx::query(
            "UPDATE messaging_push_delivery \
             SET status = $6, provider_message_id = COALESCE($7, provider_message_id), \
                 error_code = $8, error_message = $9, attempt_count = $10, \
                 next_attempt_at = CASE WHEN $6 = 'queued' THEN $11 ELSE NULL END, \
                 locked_until = NULL, lock_owner = NULL, \
                 sent_at = CASE WHEN $6 IN ('sent','delivered','opened','clicked') \
                                THEN COALESCE(sent_at, NOW()) ELSE sent_at END, \
                 delivered_at = CASE WHEN $6 IN ('delivered','opened','clicked') \
                                     THEN COALESCE(delivered_at, NOW()) ELSE delivered_at END, \
                 opened_at = CASE WHEN $6 IN ('opened','clicked') \
                                  THEN COALESCE(opened_at, NOW()) ELSE opened_at END, \
                 failed_at = CASE WHEN $6 = 'failed' THEN COALESCE(failed_at, NOW()) ELSE failed_at END, \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND delivery_id = $5 AND status <> 'cancelled'",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(&result.delivery_id)
        .bind(status)
        .bind(&result.provider_message_id)
        .bind(&result.error_code)
        .bind(&result.error_message)
        .bind(i32::try_from(result.attempt_count).unwrap_or(i32::MAX))
        .bind(next_attempt_at)
        .execute(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(())
    }

    async fn refresh_message_counters(
        &self,
        scope: &PushScope,
        message_id: &str,
    ) -> Result<PushMessageView, PushError> {
        let row = sqlx::query(
            "WITH stats AS ( \
                 SELECT COUNT(1) AS total_count, \
                        COUNT(*) FILTER (WHERE status IN ('sent','delivered','opened','clicked')) AS sent_count, \
                        COUNT(*) FILTER (WHERE status IN ('delivered','opened','clicked')) AS delivered_count, \
                        COUNT(*) FILTER (WHERE status = 'failed') AS failed_count, \
                        COUNT(*) FILTER (WHERE status IN ('opened','clicked')) AS opened_count \
                 FROM messaging_push_delivery \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND message_id = $5 \
             ) \
             UPDATE messaging_push_message m \
             SET total_count = s.total_count, sent_count = s.sent_count, \
                 delivered_count = s.delivered_count, failed_count = s.failed_count, \
                 opened_count = s.opened_count, \
                 locked_until = NULL, lock_owner = NULL, \
                 status = CASE \
                     WHEN m.status = 'cancelled' THEN m.status \
                     WHEN s.total_count = 0 THEN 'failed' \
                     WHEN s.sent_count + s.failed_count = s.total_count THEN \
                         CASE WHEN s.failed_count = 0 THEN 'sent' \
                              WHEN s.sent_count = 0 THEN 'failed' \
                              ELSE 'partial' END \
                     ELSE 'queued' \
                 END, \
                 completed_at = CASE \
                     WHEN s.total_count > 0 AND s.failed_count + s.sent_count = s.total_count \
                     THEN COALESCE(m.completed_at, NOW()) ELSE m.completed_at END, \
                 started_at = COALESCE(m.started_at, CASE WHEN s.total_count > 0 THEN NOW() ELSE m.started_at END), \
                 updated_at = NOW(), version = m.version + 1 \
             FROM stats s \
             WHERE m.tenant_id = $1 AND m.organization_id = $2 AND m.application_id = $3 \
               AND m.environment = $4 AND m.message_id = $5 \
             RETURNING m.message_id, m.message_key, m.idempotency_key, m.title, m.body, \
                       m.data_json, m.options_json, m.target_json, m.target_type, m.template_code, \
                       m.status, m.total_count, m.sent_count, m.delivered_count, m.failed_count, \
                       m.opened_count, m.failure_code, m.failure_message, m.scheduled_at, \
                       m.started_at, m.completed_at, m.created_by, m.created_at, m.updated_at, m.version",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(message_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| store_error())?
        .ok_or_else(|| PushError::not_found("message not found"))?;
        Ok(row_to_message(&row))
    }

    async fn cancel_message(
        &self,
        scope: &PushScope,
        message_id: &str,
    ) -> Result<PushMessageView, PushError> {
        let mut tx = self.pool.begin().await.map_err(|_| store_error())?;
        let row = sqlx::query(safe_sql!(
            "UPDATE messaging_push_message \
             SET status = 'cancelled', completed_at = COALESCE(completed_at, NOW()), \
                 locked_until = NULL, lock_owner = NULL, \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND message_id = $5 \
               AND status IN ('accepted','scheduled','queued','sending') \
             RETURNING {MESSAGE_COLUMNS}"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(message_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|_| store_error())?;
        let Some(row) = row else {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM messaging_push_message \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND message_id = $5)",
            )
            .bind(scope.tenant_id)
            .bind(scope.organization_id)
            .bind(&scope.application_id)
            .bind(&scope.environment)
            .bind(message_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|_| store_error())?;
            return if exists {
                Err(PushError::conflict("message can no longer be cancelled"))
            } else {
                Err(PushError::not_found("message not found"))
            };
        };
        sqlx::query(
            "UPDATE messaging_push_delivery \
             SET status = 'cancelled', locked_until = NULL, lock_owner = NULL, \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND message_id = $5 \
               AND status IN ('accepted','queued','sending')",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(message_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| store_error())?;
        tx.commit().await.map_err(|_| store_error())?;
        Ok(row_to_message(&row))
    }

    async fn record_receipt(
        &self,
        scope: &PushScope,
        record: &NewReceiptRecord,
    ) -> Result<bool, PushError> {
        let mut tx = self.pool.begin().await.map_err(|_| store_error())?;
        let row = sqlx::query(
            "SELECT delivery_id, message_id, endpoint_id, external_user_id \
             FROM messaging_push_delivery \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND message_id = $5 \
               AND (($6 <> '' AND delivery_id = $6) OR ($6 = '' AND endpoint_id = $7)) \
               AND ($8::text IS NULL OR external_user_id = $8) \
             LIMIT 1",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(&record.message_id)
        .bind(&record.delivery_id)
        .bind(&record.endpoint_id)
        .bind(&record.external_user_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|_| store_error())?
        .ok_or_else(|| PushError::not_found("delivery not found"))?;
        let delivery_id: String = row.get("delivery_id");
        let message_id: String = row.get("message_id");
        let endpoint_id: String = row.get("endpoint_id");
        let inserted = sqlx::query(
            "INSERT INTO messaging_push_receipt \
                (tenant_id, organization_id, application_id, environment, receipt_id, \
                 message_id, delivery_id, endpoint_id, event_type, external_user_id, payload_json) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
             ON CONFLICT (tenant_id, organization_id, application_id, environment, \
                          delivery_id, event_type) DO NOTHING",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(&record.receipt_id)
        .bind(&message_id)
        .bind(&delivery_id)
        .bind(&endpoint_id)
        .bind(&record.event_type)
        .bind(&record.external_user_id)
        .bind(&record.payload)
        .execute(&mut *tx)
        .await
        .map_err(|_| store_error())?
        .rows_affected()
            > 0;
        let new_status = match record.event_type.as_str() {
            "clicked" => "clicked",
            "opened" => "opened",
            _ => "delivered",
        };
        sqlx::query(
            "UPDATE messaging_push_delivery \
             SET status = CASE \
                     WHEN status IN ('failed','cancelled','clicked') THEN status \
                     WHEN $6 = 'clicked' THEN 'clicked' \
                     WHEN $6 = 'opened' THEN 'opened' \
                     WHEN status IN ('delivered','opened') THEN status \
                     ELSE 'delivered' END, \
                 delivered_at = COALESCE(delivered_at, NOW()), \
                 opened_at = CASE WHEN $6 IN ('opened','clicked') \
                                  THEN COALESCE(opened_at, NOW()) ELSE opened_at END, \
                 updated_at = NOW(), version = version + 1 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND delivery_id = $5",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(&delivery_id)
        .bind(new_status)
        .execute(&mut *tx)
        .await
        .map_err(|_| store_error())?;
        tx.commit().await.map_err(|_| store_error())?;
        Ok(inserted)
    }

    async fn purge_expired_messages(&self, limit: i64) -> Result<u64, PushError> {
        let result = sqlx::query(
            "WITH expired AS ( \
                 SELECT m.tenant_id, m.organization_id, m.application_id, m.environment, m.message_id \
                 FROM messaging_push_message m \
                 JOIN messaging_push_environment e \
                   ON e.tenant_id = m.tenant_id AND e.organization_id = m.organization_id \
                  AND e.application_id = m.application_id AND e.environment = m.environment \
                 WHERE e.message_retention_days > 0 \
                   AND m.status IN ('sent','partial','failed','cancelled','expired') \
                   AND m.updated_at < NOW() - make_interval(days => e.message_retention_days::integer) \
                 ORDER BY m.updated_at, m.message_id \
                 LIMIT $1 \
                 FOR UPDATE OF m SKIP LOCKED \
             ) \
             DELETE FROM messaging_push_message m \
             USING expired \
             WHERE m.tenant_id = expired.tenant_id \
               AND m.organization_id = expired.organization_id \
               AND m.application_id = expired.application_id \
               AND m.environment = expired.environment \
               AND m.message_id = expired.message_id",
        )
        .bind(limit)
        .execute(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(result.rows_affected())
    }

    async fn increment_usage(
        &self,
        scope: &PushScope,
        metric: &str,
        delta: i64,
    ) -> Result<(), PushError> {
        if delta <= 0 {
            return Ok(());
        }
        let period = Utc::now().format("%Y-%m").to_string();
        sqlx::query(
            "INSERT INTO messaging_push_usage \
                (tenant_id, organization_id, application_id, environment, metric, period, count, updated_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, NOW()) \
             ON CONFLICT (tenant_id, organization_id, application_id, environment, metric, period) \
             DO UPDATE SET count = messaging_push_usage.count + EXCLUDED.count, updated_at = NOW()",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(metric)
        .bind(&period)
        .bind(delta)
        .execute(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(())
    }

    async fn get_usage(&self, scope: &PushScope, period: &str) -> Result<PushUsageView, PushError> {
        let rows = sqlx::query(
            "SELECT metric, count FROM messaging_push_usage \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND period = $5",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(period)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let mut view = PushUsageView {
            period: period.to_string(),
            accepted: "0".to_string(),
            sent: "0".to_string(),
            delivered: "0".to_string(),
            failed: "0".to_string(),
            opened: "0".to_string(),
        };
        for row in rows {
            let metric: String = row.get("metric");
            let count: i64 = row.get("count");
            let text = count.to_string();
            match metric.as_str() {
                "message.accepted" => view.accepted = text,
                "delivery.sent" => view.sent = text,
                "delivery.delivered" => view.delivered = text,
                "delivery.failed" => view.failed = text,
                "delivery.opened" => view.opened = text,
                _ => {}
            }
        }
        Ok(view)
    }

    async fn usage_export(
        &self,
        scope: &PushScope,
        period: &str,
    ) -> Result<PushUsageExportView, PushError> {
        let start_date = NaiveDate::parse_from_str(&format!("{period}-01"), "%Y-%m-%d")
            .map_err(|_| PushError::bad_request("period must use YYYY-MM format"))?;
        let (year, month) = (start_date.year(), start_date.month());
        let (next_year, next_month) = if month == 12 {
            (year + 1, 1)
        } else {
            (year, month + 1)
        };
        let next_date =
            NaiveDate::from_ymd_opt(next_year, next_month, 1).ok_or_else(store_error)?;
        let start = DateTime::<Utc>::from_naive_utc_and_offset(
            start_date.and_hms_opt(0, 0, 0).ok_or_else(store_error)?,
            Utc,
        );
        let end = DateTime::<Utc>::from_naive_utc_and_offset(
            next_date.and_hms_opt(0, 0, 0).ok_or_else(store_error)?,
            Utc,
        );
        let usage = self.get_usage(scope, period).await?;

        let message_rows = sqlx::query(
            "SELECT TO_CHAR(DATE_TRUNC('day', created_at AT TIME ZONE 'UTC'), 'YYYY-MM-DD') AS day, \
                    COUNT(1) AS total \
             FROM messaging_push_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND created_at >= $5 AND created_at < $6 \
             GROUP BY 1",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(start)
        .bind(end)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let delivery_rows = sqlx::query(
            "SELECT TO_CHAR(DATE_TRUNC('day', created_at AT TIME ZONE 'UTC'), 'YYYY-MM-DD') AS day, \
                    COUNT(1) AS total, \
                    COUNT(*) FILTER (WHERE delivered_at IS NOT NULL) AS delivered, \
                    COUNT(*) FILTER (WHERE status = 'failed') AS failed \
             FROM messaging_push_delivery \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND created_at >= $5 AND created_at < $6 \
             GROUP BY 1",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(scope.environment.as_str())
        .bind(start)
        .bind(end)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let mut message_days: std::collections::HashMap<String, i64> =
            std::collections::HashMap::new();
        for row in message_rows {
            message_days.insert(row.get("day"), row.get("total"));
        }
        let mut delivery_days: std::collections::HashMap<String, (i64, i64, i64)> =
            std::collections::HashMap::new();
        for row in delivery_rows {
            delivery_days.insert(
                row.get("day"),
                (row.get("total"), row.get("delivered"), row.get("failed")),
            );
        }
        let mut daily = Vec::new();
        let mut cursor = start_date;
        while cursor < next_date {
            let key = cursor.format("%Y-%m-%d").to_string();
            let (deliveries, delivered, failed) =
                delivery_days.get(&key).copied().unwrap_or((0, 0, 0));
            daily.push(PushUsageExportDaily {
                date: key.clone(),
                messages: message_days.get(&key).copied().unwrap_or(0).to_string(),
                deliveries: deliveries.to_string(),
                delivered: delivered.to_string(),
                failed: failed.to_string(),
            });
            cursor += Duration::days(1);
        }
        Ok(PushUsageExportView {
            period: period.to_string(),
            generated_at: Utc::now().to_rfc3339(),
            accepted: usage.accepted,
            sent: usage.sent,
            delivered: usage.delivered,
            failed: usage.failed,
            opened: usage.opened,
            daily,
        })
    }

    async fn dashboard(
        &self,
        scope: &PushScope,
        days: i64,
    ) -> Result<PushDashboardView, PushError> {
        let to = Utc::now();
        let from = to - Duration::days(days);
        let message_row = sqlx::query(
            "SELECT COUNT(1) AS total_messages, \
                    COUNT(*) FILTER (WHERE status = 'sent') AS sent_messages, \
                    COUNT(*) FILTER (WHERE status = 'partial') AS partial_messages, \
                    COUNT(*) FILTER (WHERE status = 'failed') AS failed_messages \
             FROM messaging_push_message \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND created_at >= $5 AND created_at <= $6",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(from)
        .bind(to)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let delivery_row = sqlx::query(
            "SELECT COUNT(1) AS total_deliveries, \
                    COUNT(*) FILTER (WHERE delivered_at IS NOT NULL) AS delivered_deliveries, \
                    COUNT(*) FILTER (WHERE status = 'failed') AS failed_deliveries \
             FROM messaging_push_delivery \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND created_at >= $5 AND created_at <= $6",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(from)
        .bind(to)
        .fetch_one(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let total_deliveries: i64 = delivery_row.get("total_deliveries");
        let delivered_deliveries: i64 = delivery_row.get("delivered_deliveries");
        let failed_deliveries: i64 = delivery_row.get("failed_deliveries");
        let success_rate = if total_deliveries == 0 {
            0.0
        } else {
            delivered_deliveries as f64 / total_deliveries as f64
        };
        let by_provider = sqlx::query(
            "SELECT provider AS key, COUNT(1) AS total, \
                    COUNT(*) FILTER (WHERE status IN ('sent','delivered','opened','clicked')) AS sent, \
                    COUNT(*) FILTER (WHERE delivered_at IS NOT NULL) AS delivered, \
                    COUNT(*) FILTER (WHERE status = 'failed') AS failed \
             FROM messaging_push_delivery \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND created_at >= $5 AND created_at <= $6 \
             GROUP BY provider ORDER BY total DESC, provider LIMIT 20",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let by_platform = sqlx::query(
            "SELECT e.platform AS key, COUNT(1) AS total, \
                    COUNT(*) FILTER (WHERE d.status IN ('sent','delivered','opened','clicked')) AS sent, \
                    COUNT(*) FILTER (WHERE d.delivered_at IS NOT NULL) AS delivered, \
                    COUNT(*) FILTER (WHERE d.status = 'failed') AS failed \
             FROM messaging_push_delivery d \
             JOIN messaging_push_endpoint e \
               ON e.tenant_id = d.tenant_id AND e.organization_id = d.organization_id \
              AND e.application_id = d.application_id AND e.environment = d.environment \
              AND e.endpoint_id = d.endpoint_id \
             WHERE d.tenant_id = $1 AND d.organization_id = $2 AND d.application_id = $3 \
               AND d.environment = $4 AND d.created_at >= $5 AND d.created_at <= $6 \
             GROUP BY e.platform ORDER BY total DESC, e.platform LIMIT 20",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let by_status = sqlx::query(
            "SELECT status, COUNT(1) AS count FROM messaging_push_delivery \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND created_at >= $5 AND created_at <= $6 \
             GROUP BY status ORDER BY count DESC, status",
        )
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        let recent_failures = sqlx::query(safe_sql!(
            "SELECT {DELIVERY_COLUMNS} FROM messaging_push_delivery \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND status = 'failed' \
             ORDER BY COALESCE(failed_at, updated_at) DESC, delivery_id LIMIT 10"
        ))
        .bind(scope.tenant_id)
        .bind(scope.organization_id)
        .bind(&scope.application_id)
        .bind(&scope.environment)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| store_error())?;
        Ok(PushDashboardView {
            range_days: days,
            from: rfc3339(from),
            to: rfc3339(to),
            total_messages: message_row.get::<i64, _>("total_messages").to_string(),
            sent_messages: message_row.get::<i64, _>("sent_messages").to_string(),
            partial_messages: message_row.get::<i64, _>("partial_messages").to_string(),
            failed_messages: message_row.get::<i64, _>("failed_messages").to_string(),
            total_deliveries: total_deliveries.to_string(),
            delivered_deliveries: delivered_deliveries.to_string(),
            failed_deliveries: failed_deliveries.to_string(),
            success_rate,
            by_provider: by_provider.iter().map(dashboard_breakdown).collect(),
            by_platform: by_platform.iter().map(dashboard_breakdown).collect(),
            by_status: by_status
                .iter()
                .map(|row| PushDashboardStatus {
                    status: row.get("status"),
                    count: row.get::<i64, _>("count").to_string(),
                })
                .collect(),
            recent_failures: recent_failures.iter().map(row_to_delivery).collect(),
        })
    }
}

fn dashboard_breakdown(row: &sqlx::postgres::PgRow) -> PushDashboardBreakdown {
    PushDashboardBreakdown {
        key: row.get("key"),
        total: row.get::<i64, _>("total").to_string(),
        sent: row.get::<i64, _>("sent").to_string(),
        delivered: row.get::<i64, _>("delivered").to_string(),
        failed: row.get::<i64, _>("failed").to_string(),
    }
}

async fn consume_rate_limit(
    tx: &mut sqlx::PgConnection,
    scope: &PushScope,
) -> Result<(), PushError> {
    let window = Utc::now().format("%Y-%m-%dT%H:%M").to_string();
    let allowed: Option<i64> = sqlx::query_scalar(
        "INSERT INTO messaging_push_usage \
            (tenant_id, organization_id, application_id, environment, metric, period, count, updated_at) \
         SELECT $1, $2, $3, $4, 'rate.minute', $5, 1, NOW() \
         FROM messaging_push_environment e \
         WHERE e.tenant_id = $1 AND e.organization_id = $2 AND e.application_id = $3 \
           AND e.environment = $4 \
           AND (e.rate_limit_per_minute = 0 OR COALESCE(( \
                SELECT u.count FROM messaging_push_usage u \
                WHERE u.tenant_id = $1 AND u.organization_id = $2 AND u.application_id = $3 \
                  AND u.environment = $4 AND u.metric = 'rate.minute' AND u.period = $5), 0) \
                < e.rate_limit_per_minute) \
         ON CONFLICT (tenant_id, organization_id, application_id, environment, metric, period) \
         DO UPDATE SET count = messaging_push_usage.count + 1, updated_at = NOW() \
           WHERE EXISTS ( \
             SELECT 1 FROM messaging_push_environment e \
             WHERE e.tenant_id = $1 AND e.organization_id = $2 AND e.application_id = $3 \
               AND e.environment = $4 \
               AND (e.rate_limit_per_minute = 0 \
                    OR messaging_push_usage.count < e.rate_limit_per_minute)) \
         RETURNING count",
    )
    .bind(scope.tenant_id)
    .bind(scope.organization_id)
    .bind(&scope.application_id)
    .bind(&scope.environment)
    .bind(&window)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| store_error())?;
    if allowed.is_none() {
        return Err(PushError::too_many_requests(
            "rate limit exceeded for this environment",
        ));
    }
    sqlx::query(
        "DELETE FROM messaging_push_usage \
         WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
           AND environment = $4 AND metric = 'rate.minute' AND period < $5",
    )
    .bind(scope.tenant_id)
    .bind(scope.organization_id)
    .bind(&scope.application_id)
    .bind(&scope.environment)
    .bind(&window)
    .execute(&mut *tx)
    .await
    .map_err(|_| store_error())?;
    Ok(())
}

async fn consume_message_quota(
    tx: &mut sqlx::PgConnection,
    scope: &PushScope,
) -> Result<(), PushError> {
    let period = Utc::now().format("%Y-%m").to_string();
    let allowed: Option<i64> = sqlx::query_scalar(
        "INSERT INTO messaging_push_usage \
            (tenant_id, organization_id, application_id, environment, metric, period, count, updated_at) \
         SELECT $1, $2, $3, $4, 'message.accepted', $5, 1, NOW() \
         FROM messaging_push_environment e \
         WHERE e.tenant_id = $1 AND e.organization_id = $2 AND e.application_id = $3 \
           AND e.environment = $4 \
           AND (e.monthly_message_quota = 0 OR COALESCE(( \
                SELECT u.count FROM messaging_push_usage u \
                WHERE u.tenant_id = $1 AND u.organization_id = $2 AND u.application_id = $3 \
                  AND u.environment = $4 AND u.metric = 'message.accepted' AND u.period = $5), 0) \
                < e.monthly_message_quota) \
         ON CONFLICT (tenant_id, organization_id, application_id, environment, metric, period) \
         DO UPDATE SET count = messaging_push_usage.count + 1, updated_at = NOW() \
           WHERE EXISTS ( \
             SELECT 1 FROM messaging_push_environment e \
             WHERE e.tenant_id = $1 AND e.organization_id = $2 AND e.application_id = $3 \
               AND e.environment = $4 \
               AND (e.monthly_message_quota = 0 \
                    OR messaging_push_usage.count < e.monthly_message_quota)) \
         RETURNING count",
    )
    .bind(scope.tenant_id)
    .bind(scope.organization_id)
    .bind(&scope.application_id)
    .bind(&scope.environment)
    .bind(&period)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| store_error())?;
    if allowed.is_none() {
        return Err(PushError::too_many_requests(
            "monthly message quota exceeded for this environment",
        ));
    }
    Ok(())
}

fn map_endpoint_error(error: sqlx::Error) -> PushError {
    if is_unique_violation(&error) {
        PushError::conflict("deviceKey is already registered in this environment")
    } else {
        store_error()
    }
}
