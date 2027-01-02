//! Domain models, commands, views, and validation helpers for cloud push.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Admin/console caller scope resolved from verified IAM context.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushAdminSubject {
    /// Tenant id from the verified request context.
    pub tenant_id: i64,
    /// Organization id (`0` for a tenant-level login).
    pub organization_id: i64,
    /// Optional platform operator id.
    pub operator_id: Option<i64>,
}

/// Verified application/environment scope. Every store query binds all fields.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct PushScope {
    /// Tenant id.
    pub tenant_id: i64,
    /// Organization id.
    pub organization_id: i64,
    /// Push application id.
    pub application_id: String,
    /// Environment name (`development`, `test`, or `production`).
    pub environment: String,
}

impl PushScope {
    /// Validates the environment vocabulary and identifier shape.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for an invalid application id or environment.
    pub fn validate(&self) -> Result<(), crate::error::PushError> {
        crate::error::validate_environment(&self.environment)?;
        if self.application_id.trim().is_empty() || self.application_id.len() > 64 {
            return Err(crate::error::PushError::bad_request(
                "applicationId must be between 1 and 64 characters",
            ));
        }
        Ok(())
    }
}

/// Offset page response.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushPage<T> {
    /// Page items.
    pub items: Vec<T>,
    /// 1-based page number.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Total matching rows.
    pub total_items: i64,
}

/// A push application (customer-owned, tenant/org scoped).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushApplicationView {
    /// Application id.
    pub application_id: String,
    /// Stable application key (non-secret identifier).
    pub app_key: String,
    /// Display name.
    pub name: String,
    /// Description.
    pub description: String,
    /// Whether the application serves requests.
    pub enabled: bool,
    /// Creation time (RFC 3339).
    pub created_at: String,
    /// Last update time (RFC 3339).
    pub updated_at: String,
    /// Optimistic version.
    pub version: String,
}

/// One application environment.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushEnvironmentView {
    /// Environment name.
    pub environment: String,
    /// Whether this environment serves requests.
    pub enabled: bool,
    /// Monthly accepted-message quota (`0` means unlimited).
    pub monthly_message_quota: String,
    /// Per-minute request rate limit (`0` means unlimited).
    pub rate_limit_per_minute: String,
    /// Terminal message history retention in days (`0` means unlimited).
    pub message_retention_days: String,
    /// Creation time.
    pub created_at: String,
    /// Last update time.
    pub updated_at: String,
    /// Optimistic version.
    pub version: String,
}

/// Environment mutation patch.
#[derive(Clone, Debug)]
pub struct EnvironmentPatchRecord {
    /// New enabled state.
    pub enabled: Option<bool>,
    /// New monthly accepted-message quota (`0` unlimited).
    pub monthly_message_quota: Option<i64>,
    /// New per-minute request rate limit (`0` unlimited).
    pub rate_limit_per_minute: Option<i64>,
    /// New message history retention in days (`0` unlimited).
    pub message_retention_days: Option<i64>,
    /// Expected optimistic version (decimal int64 string).
    pub expected_version: Option<String>,
}

/// Update one environment's enabled state and commercial limits.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEnvironmentCommand {
    /// New enabled state.
    #[serde(default)]
    pub enabled: Option<bool>,
    /// Monthly accepted-message quota as a decimal int64 string (`0` unlimited).
    #[serde(default)]
    pub monthly_message_quota: Option<String>,
    /// Per-minute request rate limit as a decimal int64 string (`0` unlimited).
    #[serde(default)]
    pub rate_limit_per_minute: Option<String>,
    /// Terminal message history retention in days as a decimal int64 string
    /// (`0` unlimited).
    #[serde(default)]
    pub message_retention_days: Option<String>,
    /// Optimistic version guard.
    #[serde(default)]
    pub expected_version: Option<String>,
}

/// Server API credential metadata. Plaintext is returned only at creation/rotation.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushCredentialView {
    /// Credential id.
    pub credential_id: String,
    /// Display name.
    pub name: String,
    /// Credential kind (`server`).
    pub kind: String,
    /// Non-secret lookup prefix.
    pub key_prefix: String,
    /// Granted scopes.
    pub scopes: Vec<String>,
    /// `active` or `revoked`.
    pub status: String,
    /// Last successful authentication time.
    pub last_used_at: Option<String>,
    /// Revocation time.
    pub revoked_at: Option<String>,
    /// Creation time.
    pub created_at: String,
    /// Plaintext key returned only from creation or rotation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plaintext_key: Option<String>,
}

/// Provider account metadata. Secrets are write-only and never returned.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushProviderAccountView {
    /// Provider account id.
    pub provider_account_id: String,
    /// Provider code from the open-libs registry.
    pub provider: String,
    /// Display name.
    pub name: String,
    /// Non-secret provider configuration.
    pub config: Value,
    /// Whether encrypted secret material is stored.
    pub has_secret: bool,
    /// Whether the account participates in delivery.
    pub enabled: bool,
    /// Whether the account is preferred for this provider.
    pub is_default: bool,
    /// Last update time.
    pub updated_at: String,
    /// Creation time.
    pub created_at: String,
    /// Optimistic version.
    pub version: String,
}

/// Device endpoint metadata. Push tokens are write-only and never returned.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushEndpointView {
    /// Endpoint id.
    pub endpoint_id: String,
    /// Customer-owned external user id.
    pub external_user_id: String,
    /// Idempotency key for device registration inside the scope.
    pub device_key: String,
    /// Platform (`ios`, `android`, `harmonyos`, `windows`, `web`, ...).
    pub platform: String,
    /// Device class (`phone`, `tablet`, `desktop`, ...).
    pub device_type: String,
    /// Push provider code.
    pub provider: String,
    /// Optional package name / bundle id.
    pub package_name: Option<String>,
    /// Device locale.
    pub locale: Option<String>,
    /// Device timezone.
    pub timezone: Option<String>,
    /// Application version.
    pub app_version: Option<String>,
    /// OS version.
    pub os_version: Option<String>,
    /// Whether the endpoint may receive pushes.
    pub enabled: bool,
    /// User notification opt-in.
    pub opt_in: bool,
    /// `active`, `invalidated`, or `unregistered`.
    pub status: String,
    /// Subscribed topics.
    pub topics: Vec<String>,
    /// Last registration/seen time.
    pub last_seen_at: Option<String>,
    /// Invalidation time.
    pub invalidated_at: Option<String>,
    /// Creation time.
    pub created_at: String,
    /// Last update time.
    pub updated_at: String,
}

/// Push template metadata.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushTemplateView {
    /// Template id.
    pub template_id: String,
    /// Template code unique inside the scope.
    pub template_code: String,
    /// Display name.
    pub name: String,
    /// Title template with `{{variable}}` placeholders.
    pub title_template: Option<String>,
    /// Body template with `{{variable}}` placeholders.
    pub body_template: Option<String>,
    /// Default delivery options merged under request options.
    pub default_options: Value,
    /// `active`, `draft`, or `disabled`.
    pub status: String,
    /// Creation time.
    pub created_at: String,
    /// Last update time.
    pub updated_at: String,
    /// Optimistic version.
    pub version: String,
}

/// Message aggregate view.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushMessageView {
    /// Message id.
    pub message_id: String,
    /// Stable message key.
    pub message_key: String,
    /// Rendered title.
    pub title: Option<String>,
    /// Rendered body.
    pub body: Option<String>,
    /// Custom string data.
    pub data: BTreeMap<String, String>,
    /// Delivery options as submitted.
    pub options: Value,
    /// Target specification.
    pub target: Value,
    /// Template code, when rendered from a template.
    pub template_code: Option<String>,
    /// Aggregate status.
    pub status: String,
    /// Total endpoint count.
    pub total_count: String,
    /// Accepted/sent count.
    pub sent_count: String,
    /// Provider-reported delivered count.
    pub delivered_count: String,
    /// Failed count.
    pub failed_count: String,
    /// Opened count.
    pub opened_count: String,
    /// Failure code for aggregate-level failure.
    pub failure_code: Option<String>,
    /// Safe aggregate failure message.
    pub failure_message: Option<String>,
    /// Scheduled time.
    pub scheduled_at: Option<String>,
    /// Dispatch start time.
    pub started_at: Option<String>,
    /// Dispatch completion time.
    pub completed_at: Option<String>,
    /// Created-by actor id.
    pub created_by: String,
    /// Creation time.
    pub created_at: String,
    /// Last update time.
    pub updated_at: String,
    /// Optimistic version.
    pub version: String,
    /// Input idempotency key (server stored).
    pub idempotency_key: String,
}

/// One delivery attempt record.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushDeliveryView {
    /// Delivery id.
    pub delivery_id: String,
    /// Message id.
    pub message_id: String,
    /// Endpoint id.
    pub endpoint_id: String,
    /// External user id.
    pub external_user_id: String,
    /// Provider code.
    pub provider: String,
    /// Provider message id.
    pub provider_message_id: Option<String>,
    /// Delivery status.
    pub status: String,
    /// Attempt count.
    pub attempt_count: i64,
    /// Error code.
    pub error_code: Option<String>,
    /// Safe error message.
    pub error_message: Option<String>,
    /// Queue time.
    pub queued_at: String,
    /// Provider acceptance time.
    pub sent_at: Option<String>,
    /// Receipt-confirmed delivery time.
    pub delivered_at: Option<String>,
    /// Open time.
    pub opened_at: Option<String>,
    /// Failure time.
    pub failed_at: Option<String>,
    /// Creation time.
    pub created_at: String,
    /// Last update time.
    pub updated_at: String,
}

/// Usage counters for one billing period (`YYYY-MM`).
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushUsageView {
    /// Billing period (`YYYY-MM`).
    pub period: String,
    /// Messages accepted.
    pub accepted: String,
    /// Deliveries accepted by providers.
    pub sent: String,
    /// Deliveries confirmed delivered.
    pub delivered: String,
    /// Deliveries failed.
    pub failed: String,
    /// Deliveries opened.
    pub opened: String,
}

/// One day of usage-export activity for billing reconciliation.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushUsageExportDaily {
    /// UTC day (`YYYY-MM-DD`).
    pub date: String,
    /// Messages accepted that day.
    pub messages: String,
    /// Deliveries queued/created that day.
    pub deliveries: String,
    /// Deliveries confirmed delivered that day.
    pub delivered: String,
    /// Deliveries that failed that day.
    pub failed: String,
}

/// Monthly usage export plus per-day activity for one scope.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushUsageExportView {
    /// Billing period (`YYYY-MM`).
    pub period: String,
    /// Export generation time (RFC 3339).
    pub generated_at: String,
    /// Messages accepted.
    pub accepted: String,
    /// Deliveries accepted by providers.
    pub sent: String,
    /// Deliveries confirmed delivered.
    pub delivered: String,
    /// Deliveries failed.
    pub failed: String,
    /// Deliveries opened.
    pub opened: String,
    /// Per-day activity covering every day in the period.
    pub daily: Vec<PushUsageExportDaily>,
}

/// Dashboard summary for one scope and time range.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushDashboardView {
    /// Range in days.
    pub range_days: i64,
    /// Start timestamp.
    pub from: String,
    /// End timestamp.
    pub to: String,
    /// Total messages.
    pub total_messages: String,
    /// Sent messages.
    pub sent_messages: String,
    /// Partial messages.
    pub partial_messages: String,
    /// Failed messages.
    pub failed_messages: String,
    /// Total deliveries.
    pub total_deliveries: String,
    /// Delivered deliveries.
    pub delivered_deliveries: String,
    /// Failed deliveries.
    pub failed_deliveries: String,
    /// Delivery success rate in `[0,1]`.
    pub success_rate: f64,
    /// Breakdown by provider.
    pub by_provider: Vec<PushDashboardBreakdown>,
    /// Breakdown by platform.
    pub by_platform: Vec<PushDashboardBreakdown>,
    /// Breakdown by delivery status.
    pub by_status: Vec<PushDashboardStatus>,
    /// Recent failed deliveries.
    pub recent_failures: Vec<PushDeliveryView>,
}

/// Provider/platform breakdown row.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushDashboardBreakdown {
    /// Group key (provider code or platform).
    pub key: String,
    /// Total deliveries.
    pub total: String,
    /// Sent count.
    pub sent: String,
    /// Delivered count.
    pub delivered: String,
    /// Failed count.
    pub failed: String,
}

/// Delivery status distribution row.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushDashboardStatus {
    /// Status code.
    pub status: String,
    /// Count.
    pub count: String,
}

/// Provider catalog item derived from the open-libs registry.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushProviderCatalogItem {
    /// Stable provider code.
    pub code: String,
    /// Display name.
    pub display_name: String,
    /// Protocol family.
    pub protocol_family: String,
    /// Default API origin (informational; never duplicated in consumer code).
    pub api_origin: String,
    /// Supported platforms.
    pub platforms: Vec<String>,
    /// Supported device classes.
    pub device_types: Vec<String>,
    /// Batch token support.
    pub supports_batch: bool,
    /// Topic support.
    pub supports_topics: bool,
    /// Scheduling support.
    pub supports_scheduled: bool,
    /// Receipt support.
    pub supports_receipts: bool,
    /// Credential fields accepted by the provider adapter.
    pub credential_fields: Vec<PushCredentialFieldView>,
}

/// Credential field descriptor for the console catalog.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushCredentialFieldView {
    /// Field key.
    pub key: String,
    /// Required flag.
    pub required: bool,
    /// Secret flag (render as write-only).
    pub secret: bool,
    /// Description.
    pub description: String,
}

// ------------------------------------------------------------------ commands

/// Create an application.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateApplicationCommand {
    /// Display name.
    pub name: String,
    /// Optional description.
    #[serde(default)]
    pub description: String,
}

/// Update an application.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateApplicationCommand {
    /// Optional display name.
    pub name: Option<String>,
    /// Optional description.
    pub description: Option<String>,
    /// Optional enabled switch.
    pub enabled: Option<bool>,
    /// Optimistic version guard.
    pub expected_version: Option<String>,
}

/// Create a server credential.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCredentialCommand {
    /// Display name.
    pub name: String,
    /// Optional scopes; defaults to `push.send` and `push.read`.
    #[serde(default)]
    pub scopes: Option<Vec<String>>,
}

/// Create a provider account.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProviderAccountCommand {
    /// Provider code.
    pub provider: String,
    /// Display name.
    pub name: String,
    /// Non-secret configuration.
    #[serde(default = "empty_object")]
    pub config: Value,
    /// Secret configuration (write-only).
    pub secret: Value,
    /// Enabled flag.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Default-account flag.
    #[serde(default)]
    pub is_default: bool,
}

/// Update a provider account.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProviderAccountCommand {
    /// Display name.
    pub name: String,
    /// Non-secret configuration.
    #[serde(default = "empty_object")]
    pub config: Value,
    /// Optional replacement secret; omitted keeps the current secret.
    #[serde(default)]
    pub secret: Option<Value>,
    /// Enabled flag.
    pub enabled: bool,
    /// Default-account flag.
    #[serde(default)]
    pub is_default: bool,
    /// Optimistic version guard.
    pub expected_version: String,
}

/// Register or update a device endpoint.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterEndpointCommand {
    /// Optional endpoint id for updates.
    pub endpoint_id: Option<String>,
    /// External user identifier.
    pub external_user_id: String,
    /// Device key unique per scope.
    pub device_key: String,
    /// Platform name.
    pub platform: String,
    /// Device class.
    pub device_type: String,
    /// Provider code.
    pub provider: String,
    /// Provider device token / handle (write-only).
    pub token: String,
    /// Optional package/bundle id.
    #[serde(default)]
    pub package_name: Option<String>,
    /// Optional locale.
    #[serde(default)]
    pub locale: Option<String>,
    /// Optional timezone.
    #[serde(default)]
    pub timezone: Option<String>,
    /// Optional application version.
    #[serde(default)]
    pub app_version: Option<String>,
    /// Optional OS version.
    #[serde(default)]
    pub os_version: Option<String>,
    /// Enabled flag.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// User opt-in flag.
    #[serde(default = "default_true")]
    pub opt_in: bool,
    /// Topic subscriptions.
    #[serde(default)]
    pub topics: Vec<String>,
    /// Optional metadata (never returned raw secrets).
    #[serde(default)]
    pub metadata: Option<Value>,
}

/// Update endpoint preferences/topics/token.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEndpointCommand {
    /// Optional token rotation.
    pub token: Option<String>,
    /// Optional enabled switch.
    pub enabled: Option<bool>,
    /// Optional opt-in switch.
    pub opt_in: Option<bool>,
    /// Optional replacement topics.
    pub topics: Option<Vec<String>>,
    /// Optional locale.
    pub locale: Option<String>,
    /// Optional timezone.
    pub timezone: Option<String>,
    /// Optional application version.
    pub app_version: Option<String>,
    /// Optional OS version.
    pub os_version: Option<String>,
}

/// Message target input.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PushTargetSpec {
    /// All active endpoints in the scope.
    All,
    /// One external user.
    User {
        /// External user id.
        value: String,
    },
    /// A bounded explicit list of external users.
    Users {
        /// External user ids (max 1000).
        values: Vec<String>,
    },
    /// One topic.
    Topic {
        /// Topic name.
        value: String,
    },
    /// One endpoint/device.
    Device {
        /// Endpoint id or device key.
        value: String,
    },
    /// A bounded explicit list of endpoints.
    Devices {
        /// Endpoint ids or device keys (max 1000).
        values: Vec<String>,
    },
}

impl PushTargetSpec {
    /// Stable target type code.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::User { .. } => "user",
            Self::Users { .. } => "users",
            Self::Topic { .. } => "topic",
            Self::Device { .. } => "device",
            Self::Devices { .. } => "devices",
        }
    }
}

/// Delivery options for a message.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushOptions {
    /// Badge count.
    #[serde(default)]
    pub badge: Option<i32>,
    /// Sound name.
    #[serde(default)]
    pub sound: Option<String>,
    /// Rich image URL.
    #[serde(default)]
    pub image_url: Option<String>,
    /// Click action / deep link.
    #[serde(default)]
    pub click_action: Option<String>,
    /// Category / Android channel.
    #[serde(default)]
    pub category: Option<String>,
    /// Apple thread id.
    #[serde(default)]
    pub thread_id: Option<String>,
    /// Time-to-live in seconds.
    #[serde(default)]
    pub ttl_seconds: Option<u32>,
    /// Collapse key.
    #[serde(default)]
    pub collapse_key: Option<String>,
    /// Scheduled send time (RFC 3339).
    #[serde(default)]
    pub scheduled_at: Option<String>,
    /// Priority (`low`, `normal`, `high`, `urgent`).
    #[serde(default)]
    pub priority: Option<String>,
    /// Silent/data-only flag.
    #[serde(default)]
    pub silent: bool,
}

/// Send a push message.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendMessageCommand {
    /// Optional template code.
    #[serde(default)]
    pub template_code: Option<String>,
    /// Template variables.
    #[serde(default)]
    pub variables: BTreeMap<String, String>,
    /// Title (required unless provided by template).
    #[serde(default)]
    pub title: Option<String>,
    /// Body (required unless provided by template).
    #[serde(default)]
    pub body: Option<String>,
    /// Custom string data delivered to the app.
    #[serde(default)]
    pub data: BTreeMap<String, String>,
    /// Target specification.
    pub target: PushTargetSpec,
    /// Delivery options.
    #[serde(default)]
    pub options: PushOptions,
}

/// Create a template.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTemplateCommand {
    /// Template code.
    pub template_code: String,
    /// Display name.
    pub name: String,
    /// Title template.
    #[serde(default)]
    pub title_template: Option<String>,
    /// Body template.
    #[serde(default)]
    pub body_template: Option<String>,
    /// Default options.
    #[serde(default = "empty_object")]
    pub default_options: Value,
    /// Status (`draft`, `active`, `disabled`).
    #[serde(default = "default_draft")]
    pub status: String,
}

/// Update a template.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTemplateCommand {
    /// Display name.
    pub name: String,
    /// Title template.
    #[serde(default)]
    pub title_template: Option<String>,
    /// Body template.
    #[serde(default)]
    pub body_template: Option<String>,
    /// Default options.
    #[serde(default = "empty_object")]
    pub default_options: Value,
    /// Status.
    pub status: String,
    /// Optimistic version guard.
    pub expected_version: String,
}

/// Record a client-side delivery receipt.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordReceiptCommand {
    /// Optional delivery id; preferred when known.
    #[serde(default)]
    pub delivery_id: Option<String>,
    /// Message id.
    pub message_id: String,
    /// Endpoint id.
    #[serde(default)]
    pub endpoint_id: Option<String>,
    /// Event type (`delivered`, `opened`, `clicked`).
    pub event_type: String,
}

/// Message list filter.
#[derive(Clone, Debug, Default)]
pub struct MessageFilter {
    /// Optional status.
    pub status: Option<String>,
    /// Optional target type.
    pub target_type: Option<String>,
}

/// Endpoint list filter.
#[derive(Clone, Debug, Default)]
pub struct EndpointFilter {
    /// Optional external user id.
    pub external_user_id: Option<String>,
    /// Optional platform.
    pub platform: Option<String>,
    /// Optional provider.
    pub provider: Option<String>,
    /// Optional status.
    pub status: Option<String>,
}

// ---------------------------------------------------------- internal records

/// Encrypted secret material.
#[derive(Clone, Debug)]
pub struct EncodedPushSecret {
    /// AES-GCM ciphertext.
    pub ciphertext: String,
    /// Encryption key id.
    pub key_id: String,
    /// SHA-256 fingerprint of the plaintext.
    pub fingerprint: String,
}

/// New application record.
#[derive(Clone, Debug)]
pub struct NewApplicationRecord {
    /// Application id.
    pub application_id: String,
    /// Stable app key.
    pub app_key: String,
    /// Name.
    pub name: String,
    /// Description.
    pub description: String,
    /// Actor id.
    pub created_by: String,
}

/// Update application record.
#[derive(Clone, Debug)]
pub struct ApplicationPatchRecord {
    /// Optional name.
    pub name: Option<String>,
    /// Optional description.
    pub description: Option<String>,
    /// Optional enabled switch.
    pub enabled: Option<bool>,
    /// Optional expected version.
    pub expected_version: Option<String>,
}

/// Scoped provider account update.
#[derive(Clone, Debug)]
pub struct UpdateProviderAccountRecord {
    /// Name.
    pub name: String,
    /// Config.
    pub config: Value,
    /// Replacement encoded secret, if any.
    pub secret: Option<EncodedPushSecret>,
    /// Enabled.
    pub enabled: bool,
    /// Default flag.
    pub is_default: bool,
    /// Expected version.
    pub expected_version: String,
    /// Actor id.
    pub updated_by: String,
}

/// New provider account record.
#[derive(Clone, Debug)]
pub struct NewProviderAccountRecord {
    /// Provider account id.
    pub provider_account_id: String,
    /// Provider code.
    pub provider: String,
    /// Name.
    pub name: String,
    /// Non-secret config.
    pub config: Value,
    /// Encoded secret.
    pub secret: EncodedPushSecret,
    /// Enabled.
    pub enabled: bool,
    /// Default flag.
    pub is_default: bool,
    /// Actor id.
    pub created_by: String,
}

/// Provider account with encrypted secret for delivery.
#[derive(Clone, Debug)]
pub struct ProviderAccountSecretRecord {
    /// Provider account id.
    pub provider_account_id: String,
    /// Provider code.
    pub provider: String,
    /// Config.
    pub config: Value,
    /// Secret ciphertext.
    pub secret_ciphertext: String,
    /// Secret key id.
    pub secret_key_id: String,
    /// Whether enabled.
    pub enabled: bool,
    /// Whether default.
    pub is_default: bool,
}

/// Credential record used during authentication.
#[derive(Clone, Debug)]
pub struct CredentialAuthRecord {
    /// Credential id.
    pub credential_id: String,
    /// Tenant id.
    pub tenant_id: i64,
    /// Organization id.
    pub organization_id: i64,
    /// Application id.
    pub application_id: String,
    /// Environment.
    pub environment: String,
    /// Scopes.
    pub scopes: Vec<String>,
    /// Stored hash.
    pub secret_hash: String,
    /// Status.
    pub status: String,
    /// Application enabled.
    pub application_enabled: bool,
    /// Environment enabled.
    pub environment_enabled: bool,
}

/// New credential record.
#[derive(Clone, Debug)]
pub struct NewCredentialRecord {
    /// Credential id.
    pub credential_id: String,
    /// Name.
    pub name: String,
    /// Prefix.
    pub key_prefix: String,
    /// Secret hash.
    pub secret_hash: String,
    /// Scopes.
    pub scopes: Vec<String>,
    /// Actor id.
    pub created_by: String,
}

/// New endpoint record.
#[derive(Clone, Debug)]
pub struct NewEndpointRecord {
    /// Endpoint id.
    pub endpoint_id: String,
    /// External user id.
    pub external_user_id: String,
    /// Device key.
    pub device_key: String,
    /// Platform.
    pub platform: String,
    /// Device type.
    pub device_type: String,
    /// Provider.
    pub provider: String,
    /// Token hash.
    pub token_hash: String,
    /// Encoded token.
    pub token_secret: EncodedPushSecret,
    /// Package name.
    pub package_name: Option<String>,
    /// Locale.
    pub locale: Option<String>,
    /// Timezone.
    pub timezone: Option<String>,
    /// App version.
    pub app_version: Option<String>,
    /// OS version.
    pub os_version: Option<String>,
    /// Enabled.
    pub enabled: bool,
    /// Opt-in.
    pub opt_in: bool,
    /// Topics.
    pub topics: Vec<String>,
    /// Metadata.
    pub metadata: Value,
    /// Update existing endpoint id, when known.
    pub existing_endpoint_id: Option<String>,
}

/// Endpoint update record.
#[derive(Clone, Debug)]
pub struct EndpointPatchRecord {
    /// Replacement token hash/secret.
    pub token: Option<(String, EncodedPushSecret)>,
    /// Enabled.
    pub enabled: Option<bool>,
    /// Opt-in.
    pub opt_in: Option<bool>,
    /// Topics.
    pub topics: Option<Vec<String>>,
    /// Locale.
    pub locale: Option<String>,
    /// Timezone.
    pub timezone: Option<String>,
    /// App version.
    pub app_version: Option<String>,
    /// OS version.
    pub os_version: Option<String>,
}

/// Endpoint record with encrypted token used for delivery resolution.
#[derive(Clone, Debug)]
pub struct EndpointDeliveryRecord {
    /// Endpoint id.
    pub endpoint_id: String,
    /// External user id.
    pub external_user_id: String,
    /// Platform.
    pub platform: String,
    /// Device type.
    pub device_type: String,
    /// Provider.
    pub provider: String,
    /// Encoded token.
    pub token_ciphertext: String,
    /// Token key id.
    pub token_key_id: String,
    /// Endpoint status.
    pub status: String,
    /// Enabled.
    pub enabled: bool,
    /// Opt-in.
    pub opt_in: bool,
}

/// New template record.
#[derive(Clone, Debug)]
pub struct NewTemplateRecord {
    /// Template id.
    pub template_id: String,
    /// Template code.
    pub template_code: String,
    /// Name.
    pub name: String,
    /// Title template.
    pub title_template: Option<String>,
    /// Body template.
    pub body_template: Option<String>,
    /// Default options.
    pub default_options: Value,
    /// Status.
    pub status: String,
    /// Actor id.
    pub created_by: String,
}

/// Update template record.
#[derive(Clone, Debug)]
pub struct UpdateTemplateRecord {
    /// Name.
    pub name: String,
    /// Title template.
    pub title_template: Option<String>,
    /// Body template.
    pub body_template: Option<String>,
    /// Default options.
    pub default_options: Value,
    /// Status.
    pub status: String,
    /// Expected version.
    pub expected_version: String,
    /// Actor id.
    pub updated_by: String,
}

/// New message record.
#[derive(Clone, Debug)]
pub struct NewMessageRecord {
    /// Message id.
    pub message_id: String,
    /// Message key.
    pub message_key: String,
    /// Idempotency key.
    pub idempotency_key: String,
    /// Source (`open-api`, `backend-api`, `app-api`).
    pub source: String,
    /// Title.
    pub title: Option<String>,
    /// Body.
    pub body: Option<String>,
    /// Data.
    pub data: BTreeMap<String, String>,
    /// Options JSON.
    pub options: Value,
    /// Target spec.
    pub target: Value,
    /// Target type code.
    pub target_type: String,
    /// Template code.
    pub template_code: Option<String>,
    /// Initial status.
    pub status: String,
    /// Scheduled time.
    pub scheduled_at: Option<String>,
    /// Failure code.
    pub failure_code: Option<String>,
    /// Failure message.
    pub failure_message: Option<String>,
    /// Actor id.
    pub created_by: String,
}

/// New delivery record.
#[derive(Clone, Debug)]
pub struct NewDeliveryRecord {
    /// Delivery id.
    pub delivery_id: String,
    /// Message id.
    pub message_id: String,
    /// Endpoint id.
    pub endpoint_id: String,
    /// External user id.
    pub external_user_id: String,
    /// Provider.
    pub provider: String,
}

/// Delivery launch record.
#[derive(Clone, Debug)]
pub struct PendingDeliveryRecord {
    /// Delivery id.
    pub delivery_id: String,
    /// Endpoint id.
    pub endpoint_id: String,
    /// Provider code.
    pub provider: String,
    /// Attempt count.
    pub attempt_count: i64,
}

/// Result of one provider attempt.
#[derive(Clone, Debug)]
pub struct DeliveryResultRecord {
    /// Delivery id.
    pub delivery_id: String,
    /// New status.
    pub status: String,
    /// Provider message id.
    pub provider_message_id: Option<String>,
    /// Error code.
    pub error_code: Option<String>,
    /// Error message.
    pub error_message: Option<String>,
    /// Attempt count.
    pub attempt_count: i64,
    /// Whether endpoint should be invalidated.
    pub token_invalid: bool,
    /// Next retry time (RFC 3339) when the delivery is re-queued.
    pub next_attempt_at: Option<String>,
}

/// A scheduled message claimed by a worker.
#[derive(Clone, Debug)]
pub struct ScheduledMessageRecord {
    /// Message scope.
    pub scope: PushScope,
    /// Message view.
    pub message: PushMessageView,
}

/// A due delivery claimed by a worker, with everything required to dispatch it.
#[derive(Clone, Debug)]
pub struct DueDeliveryRecord {
    /// Delivery scope.
    pub scope: PushScope,
    /// Delivery id.
    pub delivery_id: String,
    /// Message id.
    pub message_id: String,
    /// Provider code.
    pub provider: String,
    /// Attempts already made.
    pub attempt_count: i64,
    /// Endpoint with decrypted-token ciphertext references.
    pub endpoint: EndpointDeliveryRecord,
    /// Message title.
    pub title: Option<String>,
    /// Message body.
    pub body: Option<String>,
    /// Custom data.
    pub data: BTreeMap<String, String>,
    /// Delivery options JSON.
    pub options: Value,
}

/// New receipt record.
#[derive(Clone, Debug)]
pub struct NewReceiptRecord {
    /// Receipt id.
    pub receipt_id: String,
    /// Message id.
    pub message_id: String,
    /// Delivery id.
    pub delivery_id: String,
    /// Endpoint id.
    pub endpoint_id: String,
    /// Event type.
    pub event_type: String,
    /// Actor/external user id.
    pub external_user_id: Option<String>,
    /// Payload JSON.
    pub payload: Value,
}

/// Dashboard query result is assembled in the store.
pub type PushDashboardRecord = PushDashboardView;

/// Empty JSON object helper for serde defaults.
#[must_use]
pub fn empty_object() -> Value {
    Value::Object(serde_json::Map::new())
}

fn default_true() -> bool {
    true
}

fn default_draft() -> String {
    "draft".to_string()
}
