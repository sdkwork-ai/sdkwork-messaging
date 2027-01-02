//! Durable dispatch: inline immediate delivery attempts, scheduled-message
//! materialization, and the leased background retry loop.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{Duration as ChronoDuration, Utc};
use futures::stream::{self, StreamExt};
use sdkwork_open::push::{PushDeliveryResult, PushNotification, PushSendRequest, PushTarget};
use sdkwork_utils_rust::uuid;

use super::{
    build_notification, parse_device_type, parse_platform, secret_context, validate_target,
    PushService, MAX_DISPATCH_ATTEMPTS, MAX_FANOUT_ENDPOINTS,
};
use crate::domain::{
    DeliveryResultRecord, DueDeliveryRecord, EndpointDeliveryRecord, NewDeliveryRecord,
    PushOptions, PushScope, PushTargetSpec,
};
use crate::error::{PushError, PushErrorKind};
use crate::ports::{PushProviderFactory, PushSecretCodec, PushStore};

const DISPATCH_CONCURRENCY: usize = 8;
const INLINE_QUICK_ATTEMPTS: i64 = 2;
const WORKER_DEFAULT_POLL_MS: u64 = 1_000;
const WORKER_DEFAULT_BATCH_SIZE: i64 = 50;
const WORKER_DEFAULT_TIMEOUT_SECS: u64 = 60;
const WORKER_DEFAULT_RETENTION_SWEEP_SECS: u64 = 60;

/// Summary of one durable dispatch cycle.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PushDispatchReport {
    /// Scheduled messages claimed from the due queue.
    pub messages_claimed: usize,
    /// Scheduled messages whose endpoint deliveries were enqueued.
    pub messages_enqueued: usize,
    /// Scheduled messages failed because they could not be prepared.
    pub messages_failed: usize,
    /// Queued deliveries claimed for provider dispatch.
    pub deliveries_claimed: usize,
    /// Deliveries accepted by their provider.
    pub deliveries_sent: usize,
    /// Deliveries re-queued for a later retry.
    pub deliveries_retried: usize,
    /// Deliveries permanently failed in this cycle.
    pub deliveries_failed: usize,
}

/// Configuration for the background cloud push dispatch loop.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PushDispatchWorkerConfig {
    /// Whether the host should spawn the background worker.
    pub enabled: bool,
    /// Delay between dispatch cycles.
    pub poll_interval: Duration,
    /// Maximum scheduled messages and deliveries claimed per cycle.
    pub batch_size: i64,
    /// Upper bound for one dispatch cycle before it is treated as timed out.
    pub cycle_timeout: Duration,
    /// Interval between bounded retention cleanup sweeps.
    pub retention_sweep_interval: Duration,
}

impl Default for PushDispatchWorkerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            poll_interval: Duration::from_millis(WORKER_DEFAULT_POLL_MS),
            batch_size: WORKER_DEFAULT_BATCH_SIZE,
            cycle_timeout: Duration::from_secs(WORKER_DEFAULT_TIMEOUT_SECS),
            retention_sweep_interval: Duration::from_secs(WORKER_DEFAULT_RETENTION_SWEEP_SECS),
        }
    }
}

impl PushDispatchWorkerConfig {
    /// Reads worker settings from the process environment:
    /// `SDKWORK_MESSAGING_PUSH_WORKER_ENABLED`,
    /// `SDKWORK_MESSAGING_PUSH_WORKER_POLL_MS`,
    /// `SDKWORK_MESSAGING_PUSH_WORKER_BATCH_SIZE`,
    /// `SDKWORK_MESSAGING_PUSH_WORKER_CYCLE_TIMEOUT_SECS`, and
    /// `SDKWORK_MESSAGING_PUSH_WORKER_RETENTION_SWEEP_SECS`.
    ///
    /// Invalid or out-of-range values fall back to bounded defaults so a bad
    /// environment variable never disables durable delivery silently.
    #[must_use]
    pub fn from_env() -> Self {
        let enabled = match std::env::var("SDKWORK_MESSAGING_PUSH_WORKER_ENABLED") {
            Ok(value) => !matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "0" | "false" | "no" | "off"
            ),
            Err(_) => true,
        };
        let poll_ms = std::env::var("SDKWORK_MESSAGING_PUSH_WORKER_POLL_MS")
            .ok()
            .and_then(|value| value.trim().parse::<u64>().ok())
            .map(|value| value.clamp(100, 600_000))
            .unwrap_or(WORKER_DEFAULT_POLL_MS);
        let batch_size = std::env::var("SDKWORK_MESSAGING_PUSH_WORKER_BATCH_SIZE")
            .ok()
            .and_then(|value| value.trim().parse::<i64>().ok())
            .map(|value| value.clamp(1, 200))
            .unwrap_or(WORKER_DEFAULT_BATCH_SIZE);
        let timeout_secs = std::env::var("SDKWORK_MESSAGING_PUSH_WORKER_CYCLE_TIMEOUT_SECS")
            .ok()
            .and_then(|value| value.trim().parse::<u64>().ok())
            .map(|value| value.clamp(1, 600))
            .unwrap_or(WORKER_DEFAULT_TIMEOUT_SECS);
        let retention_sweep_secs =
            std::env::var("SDKWORK_MESSAGING_PUSH_WORKER_RETENTION_SWEEP_SECS")
                .ok()
                .and_then(|value| value.trim().parse::<u64>().ok())
                .map(|value| value.clamp(10, 3600))
                .unwrap_or(WORKER_DEFAULT_RETENTION_SWEEP_SECS);
        Self {
            enabled,
            poll_interval: Duration::from_millis(poll_ms),
            batch_size,
            cycle_timeout: Duration::from_secs(timeout_secs),
            retention_sweep_interval: Duration::from_secs(retention_sweep_secs),
        }
    }
}

/// Generates a process-unique lease owner id (bounded to 64 characters).
#[must_use]
pub fn push_worker_id() -> String {
    let suffix = uuid().replace('-', "");
    format!("push-{}-{}", std::process::id(), &suffix[..16])
}

/// Runs the dispatch loop until the task is cancelled by its owner.
///
/// The spawned task is owned by the API host process. Multi-replica hosts are
/// safe because message and delivery claims use `FOR UPDATE SKIP LOCKED` with
/// expiring leases.
pub async fn run_push_dispatch_worker(
    service: Arc<PushService>,
    worker_id: String,
    config: PushDispatchWorkerConfig,
) {
    let mut last_retention_sweep = Instant::now();
    loop {
        match tokio::time::timeout(
            config.cycle_timeout,
            service.run_dispatch_cycle(&worker_id, config.batch_size),
        )
        .await
        {
            Ok(Ok(_report)) => {}
            Ok(Err(error)) => {
                eprintln!("messaging push dispatch cycle failed: {error}");
            }
            Err(_) => {
                eprintln!("messaging push dispatch cycle exceeded its timeout");
            }
        }
        if last_retention_sweep.elapsed() >= config.retention_sweep_interval {
            match service.purge_expired_messages(config.batch_size).await {
                Ok(purged) if purged > 0 => {
                    eprintln!("messaging push retention sweep removed {purged} expired messages");
                }
                Ok(_) => {}
                Err(error) => {
                    eprintln!("messaging push retention sweep failed: {error}");
                }
            }
            last_retention_sweep = Instant::now();
        }
        tokio::time::sleep(config.poll_interval).await;
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DeliveryDisposition {
    Sent,
    Retried,
    Failed,
}

#[derive(Clone, Debug)]
struct AttemptResult {
    accepted: bool,
    retryable: bool,
    token_invalid: bool,
    provider_message_id: Option<String>,
    error_code: Option<String>,
    error_message: Option<String>,
}

impl AttemptResult {
    fn failure(code: &str, message: impl Into<String>) -> Self {
        Self {
            accepted: false,
            retryable: false,
            token_invalid: false,
            provider_message_id: None,
            error_code: Some(code.to_string()),
            error_message: Some(truncate_message(message.into())),
        }
    }
}

impl From<PushDeliveryResult> for AttemptResult {
    fn from(result: PushDeliveryResult) -> Self {
        Self {
            accepted: result.accepted,
            retryable: result.retryable && !result.accepted,
            token_invalid: result.token_invalid && !result.accepted,
            provider_message_id: result.provider_message_id,
            error_code: result.error_code,
            error_message: result.error_message.map(truncate_message),
        }
    }
}

fn truncate_message(message: String) -> String {
    message.chars().take(300).collect()
}

fn retry_at(attempts: i64) -> String {
    let exponent = (attempts.max(1) - 1).clamp(0, 6) as u32;
    let delay_seconds = 30_i64.saturating_mul(1_i64 << exponent);
    (Utc::now() + ChronoDuration::seconds(delay_seconds)).to_rfc3339()
}

async fn try_send_once(
    store: Arc<dyn PushStore>,
    codec: Arc<dyn PushSecretCodec>,
    factory: Arc<dyn PushProviderFactory>,
    scope: &PushScope,
    endpoint: &EndpointDeliveryRecord,
    notification: &PushNotification,
) -> Result<AttemptResult, PushError> {
    let account = match store
        .find_provider_account_for_delivery(scope, &endpoint.provider)
        .await?
    {
        Some(account) => account,
        None => {
            return Ok(AttemptResult::failure(
                "provider_not_configured",
                format!(
                    "no enabled `{}` provider account is configured for this environment",
                    endpoint.provider
                ),
            ));
        }
    };
    let token = match codec.decode(
        &secret_context(scope, "endpoint_token"),
        &endpoint.token_key_id,
        &endpoint.token_ciphertext,
    ) {
        Ok(token) => token,
        Err(_) => {
            return Ok(AttemptResult {
                accepted: false,
                retryable: false,
                token_invalid: true,
                provider_message_id: None,
                error_code: Some("endpoint_token_invalid".to_string()),
                error_message: Some("endpoint token could not be decrypted".to_string()),
            });
        }
    };
    let secret_json = match codec.decode(
        &secret_context(scope, "provider_account"),
        &account.secret_key_id,
        &account.secret_ciphertext,
    ) {
        Ok(secret) => secret,
        Err(_) => {
            return Ok(AttemptResult::failure(
                "provider_credential_invalid",
                "provider credential could not be decrypted",
            ));
        }
    };
    let secret: serde_json::Value = match serde_json::from_str(&secret_json) {
        Ok(secret) => secret,
        Err(_) => {
            return Ok(AttemptResult::failure(
                "provider_credential_invalid",
                "stored provider credential is not valid JSON",
            ));
        }
    };
    let provider = match factory.build(&account.provider, &account.config, &secret) {
        Ok(provider) => provider,
        Err(error) => {
            return Ok(AttemptResult::failure(
                "provider_config_error",
                error.message(),
            ))
        }
    };
    let platform = match parse_platform(&endpoint.platform) {
        Ok(platform) => platform,
        Err(error) => return Ok(AttemptResult::failure("invalid_platform", error.message())),
    };
    let device_type = match parse_device_type(&endpoint.device_type) {
        Ok(device_type) => device_type,
        Err(error) => {
            return Ok(AttemptResult::failure(
                "invalid_device_type",
                error.message(),
            ))
        }
    };
    let request = PushSendRequest {
        target: PushTarget {
            token,
            platform,
            device_type,
        },
        notification: notification.clone(),
    };
    match provider.send(&request).await {
        Ok(result) => Ok(AttemptResult::from(result)),
        Err(error) => Ok(AttemptResult {
            accepted: false,
            retryable: true,
            token_invalid: false,
            provider_message_id: None,
            error_code: Some("provider_error".to_string()),
            error_message: Some(truncate_message(error.to_string())),
        }),
    }
}

async fn record_attempt(
    store: &Arc<dyn PushStore>,
    scope: &PushScope,
    delivery_id: &str,
    endpoint_id: &str,
    attempts: i64,
    result: AttemptResult,
) -> Result<DeliveryDisposition, PushError> {
    let token_invalid = result.token_invalid;
    let (status, next_attempt_at, disposition) = if result.accepted {
        ("sent", None, DeliveryDisposition::Sent)
    } else if token_invalid {
        ("failed", None, DeliveryDisposition::Failed)
    } else if result.retryable && attempts < MAX_DISPATCH_ATTEMPTS {
        (
            "queued",
            Some(retry_at(attempts)),
            DeliveryDisposition::Retried,
        )
    } else {
        ("failed", None, DeliveryDisposition::Failed)
    };
    let error_code = if result.accepted {
        None
    } else {
        result
            .error_code
            .or_else(|| Some("provider_rejected".to_string()))
    };
    let error_message = if result.accepted {
        None
    } else {
        result.error_message
    };
    store
        .apply_delivery_result(
            scope,
            &DeliveryResultRecord {
                delivery_id: delivery_id.to_string(),
                status: status.to_string(),
                provider_message_id: result.provider_message_id,
                error_code,
                error_message,
                attempt_count: attempts,
                token_invalid,
                next_attempt_at,
            },
        )
        .await?;
    if token_invalid {
        let _ = store.invalidate_endpoint(scope, endpoint_id).await;
    }
    Ok(disposition)
}

/// Dispatches one immediately-created delivery from an API request with two
/// quick attempts, then hands retryable failures to the durable worker queue.
#[allow(clippy::too_many_arguments)]
pub(super) async fn dispatch_inline_delivery(
    store: Arc<dyn PushStore>,
    codec: Arc<dyn PushSecretCodec>,
    factory: Arc<dyn PushProviderFactory>,
    scope: PushScope,
    delivery_id: String,
    endpoint: EndpointDeliveryRecord,
    notification: PushNotification,
) -> Result<(), PushError> {
    let mut attempts = 0_i64;
    loop {
        attempts += 1;
        let result = try_send_once(
            store.clone(),
            codec.clone(),
            factory.clone(),
            &scope,
            &endpoint,
            &notification,
        )
        .await?;
        let can_retry = result.retryable && !result.token_invalid;
        if !result.accepted && can_retry && attempts < INLINE_QUICK_ATTEMPTS {
            tokio::time::sleep(Duration::from_millis(50 * attempts as u64)).await;
            continue;
        }
        record_attempt(
            &store,
            &scope,
            &delivery_id,
            &endpoint.endpoint_id,
            attempts,
            result,
        )
        .await?;
        return Ok(());
    }
}

async fn dispatch_worker_delivery(
    store: Arc<dyn PushStore>,
    codec: Arc<dyn PushSecretCodec>,
    factory: Arc<dyn PushProviderFactory>,
    record: DueDeliveryRecord,
) -> Result<(PushScope, String, DeliveryDisposition), PushError> {
    let scope = record.scope.clone();
    let message_id = record.message_id.clone();
    let attempts = record.attempt_count.saturating_add(1);
    let result = if record.endpoint.status != "active"
        || !record.endpoint.enabled
        || !record.endpoint.opt_in
        || record.endpoint.token_ciphertext.is_empty()
    {
        AttemptResult::failure(
            "endpoint_unavailable",
            "endpoint is disabled, unsubscribed, or no longer active",
        )
    } else if record.attempt_count >= MAX_DISPATCH_ATTEMPTS {
        AttemptResult::failure(
            "max_attempts_exceeded",
            "delivery exceeded the maximum number of attempts",
        )
    } else {
        let options = match serde_json::from_value::<PushOptions>(record.options.clone()) {
            Ok(options) => options,
            Err(error) => {
                let result = AttemptResult::failure(
                    "invalid_message_options",
                    format!("stored delivery options are invalid: {error}"),
                );
                record_attempt(
                    &store,
                    &scope,
                    &record.delivery_id,
                    &record.endpoint.endpoint_id,
                    attempts,
                    result,
                )
                .await?;
                return Ok((scope, message_id, DeliveryDisposition::Failed));
            }
        };
        match build_notification(record.title, record.body, record.data, &options) {
            Ok(notification) => {
                try_send_once(
                    store.clone(),
                    codec,
                    factory,
                    &scope,
                    &record.endpoint,
                    &notification,
                )
                .await?
            }
            Err(error) => AttemptResult::failure("invalid_message", error.message()),
        }
    };
    let disposition = record_attempt(
        &store,
        &scope,
        &record.delivery_id,
        &record.endpoint.endpoint_id,
        attempts,
        result,
    )
    .await?;
    Ok((scope, message_id, disposition))
}

impl PushService {
    /// Runs one bounded durable dispatch cycle: claim due scheduled messages,
    /// materialize their deliveries, then claim and dispatch due deliveries.
    ///
    /// # Errors
    ///
    /// Returns validation errors for the worker id or batch size, and storage
    /// or provider errors that abort the cycle. Failed deliveries are isolated
    /// per item where possible.
    pub async fn run_dispatch_cycle(
        &self,
        worker_id: &str,
        batch_size: i64,
    ) -> Result<PushDispatchReport, PushError> {
        let worker_id = worker_id.trim();
        if worker_id.is_empty() || worker_id.len() > 64 {
            return Err(PushError::bad_request(
                "workerId must be between 1 and 64 characters",
            ));
        }
        if !(1..=200).contains(&batch_size) {
            return Err(PushError::bad_request(
                "batchSize must be between 1 and 200",
            ));
        }
        let mut report = PushDispatchReport::default();
        let due_messages = self.store.claim_due_messages(batch_size, worker_id).await?;
        report.messages_claimed = due_messages.len();
        for record in due_messages {
            let scope = record.scope.clone();
            let message_id = record.message.message_id.clone();
            let target =
                match serde_json::from_value::<PushTargetSpec>(record.message.target.clone()) {
                    Ok(target) => target,
                    Err(error) => {
                        let message =
                            truncate_message(format!("stored target is invalid: {error}"));
                        self.store
                            .fail_message(&scope, &message_id, "invalid_target", &message)
                            .await?;
                        report.messages_failed += 1;
                        continue;
                    }
                };
            if let Err(error) = validate_target(&target) {
                self.store
                    .fail_message(
                        &scope,
                        &message_id,
                        "invalid_target",
                        &truncate_message(error.message().to_string()),
                    )
                    .await?;
                report.messages_failed += 1;
                continue;
            }
            let endpoints = self
                .store
                .resolve_endpoints(&scope, &target, MAX_FANOUT_ENDPOINTS)
                .await?;
            if endpoints.is_empty() {
                self.store
                    .fail_message(
                        &scope,
                        &message_id,
                        "no_active_targets",
                        "no active endpoint matches the target",
                    )
                    .await?;
                report.messages_failed += 1;
                continue;
            }
            let deliveries: Vec<NewDeliveryRecord> = endpoints
                .iter()
                .map(|endpoint| NewDeliveryRecord {
                    delivery_id: format!("dlv_{}", uuid().replace('-', "")),
                    message_id: message_id.clone(),
                    endpoint_id: endpoint.endpoint_id.clone(),
                    external_user_id: endpoint.external_user_id.clone(),
                    provider: endpoint.provider.clone(),
                })
                .collect();
            match self
                .store
                .enqueue_message_deliveries(&scope, &message_id, &deliveries)
                .await
            {
                Ok(_) => report.messages_enqueued += 1,
                Err(error) if error.kind() == PushErrorKind::Conflict => {
                    // The message was cancelled after being claimed; nothing to send.
                }
                Err(error) => return Err(error),
            }
        }

        let due_deliveries = self
            .store
            .claim_due_deliveries(batch_size, worker_id)
            .await?;
        report.deliveries_claimed = due_deliveries.len();
        let results = stream::iter(due_deliveries)
            .map(|record| {
                let store = self.store.clone();
                let codec = self.secret_codec.clone();
                let factory = self.provider_factory.clone();
                async move { dispatch_worker_delivery(store, codec, factory, record).await }
            })
            .buffer_unordered(DISPATCH_CONCURRENCY)
            .collect::<Vec<_>>()
            .await;
        let mut touched: HashSet<(PushScope, String)> = HashSet::new();
        let mut usage: HashMap<(PushScope, &'static str), i64> = HashMap::new();
        let mut first_error: Option<PushError> = None;
        for result in results {
            match result {
                Ok((scope, message_id, disposition)) => {
                    touched.insert((scope.clone(), message_id));
                    match disposition {
                        DeliveryDisposition::Sent => {
                            report.deliveries_sent += 1;
                            *usage.entry((scope, "delivery.sent")).or_insert(0) += 1;
                        }
                        DeliveryDisposition::Retried => {
                            report.deliveries_retried += 1;
                        }
                        DeliveryDisposition::Failed => {
                            report.deliveries_failed += 1;
                            *usage.entry((scope, "delivery.failed")).or_insert(0) += 1;
                        }
                    }
                }
                Err(error) => {
                    if first_error.is_none() {
                        first_error = Some(error);
                    }
                }
            }
        }
        for ((scope, metric), delta) in usage {
            self.store.increment_usage(&scope, metric, delta).await?;
        }
        for (scope, message_id) in touched {
            self.store
                .refresh_message_counters(&scope, &message_id)
                .await?;
        }
        if let Some(error) = first_error {
            return Err(error);
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_backoff_grows_and_is_parseable() {
        let first = chrono::DateTime::parse_from_rfc3339(&retry_at(1)).expect("retry timestamp");
        let fifth = chrono::DateTime::parse_from_rfc3339(&retry_at(5)).expect("retry timestamp");
        assert!(fifth > first);
        assert!(fifth.signed_duration_since(first).num_seconds() >= 200);
        assert!(chrono::DateTime::parse_from_rfc3339(&retry_at(99)).is_ok());
    }

    #[test]
    fn accepted_result_is_never_retryable() {
        let result = AttemptResult::from(PushDeliveryResult {
            accepted: true,
            provider_message_id: Some("provider-1".to_string()),
            retryable: true,
            token_invalid: true,
            error_code: None,
            error_message: None,
        });
        assert!(result.accepted);
        assert!(!result.retryable);
        assert!(!result.token_invalid);
    }

    #[test]
    fn rejects_provider_token_retries_by_marking_invalid() {
        let result = AttemptResult::from(PushDeliveryResult {
            accepted: false,
            provider_message_id: None,
            retryable: true,
            token_invalid: true,
            error_code: Some("Unregistered".to_string()),
            error_message: Some("token is invalid".to_string()),
        });
        assert!(!result.accepted);
        assert!(result.retryable);
        assert!(result.token_invalid);
    }

    #[test]
    fn truncates_provider_messages() {
        let long = "x".repeat(1_000);
        assert_eq!(truncate_message(long).chars().count(), 300);
        let short = "provider error".to_string();
        assert_eq!(truncate_message(short.clone()), short);
    }

    #[test]
    fn default_worker_config_is_bounded() {
        let config = PushDispatchWorkerConfig::default();
        assert!(config.enabled);
        assert_eq!(config.batch_size, 50);
        assert_eq!(config.poll_interval, Duration::from_millis(1_000));
        assert_eq!(config.cycle_timeout, Duration::from_secs(60));
        assert_eq!(config.retention_sweep_interval, Duration::from_secs(60));
    }
}
