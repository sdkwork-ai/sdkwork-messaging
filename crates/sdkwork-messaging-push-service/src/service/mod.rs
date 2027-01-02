//! Cloud push application service: validation, tenant scoping, orchestration,
//! provider dispatch, receipts, and metering.

mod providers;
mod secret;
mod worker;

pub use providers::OpenLibsPushProviderFactory;
pub use secret::AesGcmPushSecretCodec;
pub use worker::{
    push_worker_id, run_push_dispatch_worker, PushDispatchReport, PushDispatchWorkerConfig,
};

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use chrono::{DateTime, Datelike, Utc};
use futures::stream::{self, StreamExt};
use sdkwork_open::push::{
    provider_registry, provider_supports, PushCredentialField, PushDeviceType, PushNotification,
    PushPlatform, PushPriority,
};
use sdkwork_utils_rust::{secure_compare, sha256_hash, uuid};
use serde_json::{json, Value};

use crate::domain::{
    empty_object, ApplicationPatchRecord, CreateApplicationCommand, CreateCredentialCommand,
    CreateProviderAccountCommand, CreateTemplateCommand, EndpointDeliveryRecord, EndpointFilter,
    EndpointPatchRecord, EnvironmentPatchRecord, MessageFilter, NewApplicationRecord,
    NewCredentialRecord, NewDeliveryRecord, NewEndpointRecord, NewMessageRecord,
    NewProviderAccountRecord, NewReceiptRecord, NewTemplateRecord, PushAdminSubject,
    PushApplicationView, PushCredentialFieldView, PushCredentialView, PushDashboardView,
    PushDeliveryView, PushEndpointView, PushEnvironmentView, PushMessageView, PushOptions,
    PushPage, PushProviderAccountView, PushProviderCatalogItem, PushScope, PushTargetSpec,
    PushTemplateView, PushUsageView, RecordReceiptCommand, RegisterEndpointCommand,
    SendMessageCommand, UpdateApplicationCommand, UpdateEndpointCommand, UpdateEnvironmentCommand,
    UpdateProviderAccountCommand, UpdateTemplateCommand,
};
use crate::error::{validate_environment, PushError};
use crate::ports::{PushProviderFactory, PushSecretCodec, PushSecretContext, PushStore};

const DEFAULT_SCOPES: &[&str] = &["push.send", "push.read"];
const MAX_FANOUT_ENDPOINTS: i64 = 5_000;
const MAX_TOPICS_PER_ENDPOINT: usize = 20;
const MAX_TOKEN_BYTES: usize = 8_192;
const MAX_DISPATCH_ATTEMPTS: i64 = 5;

/// Verified server API credential principal.
#[derive(Clone, Debug)]
pub struct VerifiedPushCredential {
    /// Verified application/environment scope.
    pub scope: PushScope,
    /// Credential id.
    pub credential_id: String,
    /// Granted scopes.
    pub scopes: Vec<String>,
}

/// Cloud push use-case service.
pub struct PushService {
    store: Arc<dyn PushStore>,
    secret_codec: Arc<dyn PushSecretCodec>,
    provider_factory: Arc<dyn PushProviderFactory>,
}

impl PushService {
    /// Creates a service from its store and provider ports.
    #[must_use]
    pub fn new(
        store: Arc<dyn PushStore>,
        secret_codec: Arc<dyn PushSecretCodec>,
        provider_factory: Arc<dyn PushProviderFactory>,
    ) -> Self {
        Self {
            store,
            secret_codec,
            provider_factory,
        }
    }

    /// Returns the provider catalog derived from the open-libs registry.
    #[must_use]
    pub fn provider_catalog(&self) -> Vec<PushProviderCatalogItem> {
        provider_registry()
            .iter()
            .map(|descriptor| PushProviderCatalogItem {
                code: descriptor.code.to_string(),
                display_name: descriptor.display_name.to_string(),
                protocol_family: descriptor.protocol_family.to_string(),
                api_origin: descriptor.api_origin.to_string(),
                platforms: descriptor
                    .platforms
                    .iter()
                    .map(|platform| platform.as_str().to_string())
                    .collect(),
                device_types: descriptor
                    .device_types
                    .iter()
                    .map(|device| device.as_str().to_string())
                    .collect(),
                supports_batch: descriptor.supports_batch,
                supports_topics: descriptor.supports_topics,
                supports_scheduled: descriptor.supports_scheduled,
                supports_receipts: descriptor.supports_receipts,
                credential_fields: descriptor
                    .credential_fields
                    .iter()
                    .map(credential_field_view)
                    .collect(),
            })
            .collect()
    }

    // ------------------------------------------------------------ applications

    /// Lists applications.
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn list_applications(
        &self,
        subject: &PushAdminSubject,
        page: i64,
        page_size: i64,
        query: Option<&str>,
    ) -> Result<PushPage<PushApplicationView>, PushError> {
        validate_page(page, page_size)?;
        self.store
            .list_applications(subject, page, page_size, query)
            .await
    }

    /// Loads one application.
    ///
    /// # Errors
    ///
    /// Returns not-found for unknown applications.
    pub async fn get_application(
        &self,
        subject: &PushAdminSubject,
        application_id: &str,
    ) -> Result<PushApplicationView, PushError> {
        self.store
            .get_application(subject.tenant_id, subject.organization_id, application_id)
            .await
    }

    /// Creates an application with `development`, `test`, and `production`
    /// environments.
    ///
    /// # Errors
    ///
    /// Returns validation or conflict errors.
    pub async fn create_application(
        &self,
        subject: &PushAdminSubject,
        command: &CreateApplicationCommand,
    ) -> Result<PushApplicationView, PushError> {
        let name = validate_name(&command.name, "name", 128)?;
        let description = validate_optional_text(Some(&command.description), "description", 512)?
            .unwrap_or_default();
        let record = NewApplicationRecord {
            application_id: new_id("app"),
            app_key: new_app_key(),
            name,
            description,
            created_by: actor_id(subject),
        };
        self.store.create_application(subject, &record).await
    }

    /// Updates an application.
    ///
    /// # Errors
    ///
    /// Returns validation, not-found, or conflict errors.
    pub async fn update_application(
        &self,
        subject: &PushAdminSubject,
        application_id: &str,
        command: &UpdateApplicationCommand,
    ) -> Result<PushApplicationView, PushError> {
        let patch = ApplicationPatchRecord {
            name: command
                .name
                .as_deref()
                .map(|value| validate_name(value, "name", 128))
                .transpose()?,
            description: command
                .description
                .as_deref()
                .map(|value| validate_optional_text(Some(value), "description", 512))
                .transpose()?
                .flatten(),
            enabled: command.enabled,
            expected_version: command.expected_version.clone(),
        };
        self.store
            .update_application(
                subject,
                subject.tenant_id,
                subject.organization_id,
                application_id,
                &patch,
            )
            .await
    }

    /// Lists environments of one application.
    ///
    /// # Errors
    ///
    /// Returns not-found for unknown applications.
    pub async fn list_environments(
        &self,
        subject: &PushAdminSubject,
        application_id: &str,
    ) -> Result<Vec<PushEnvironmentView>, PushError> {
        self.store
            .list_environments(subject.tenant_id, subject.organization_id, application_id)
            .await
    }

    /// Updates one environment's enabled state and/or commercial limits.
    ///
    /// # Errors
    ///
    /// Returns validation, not-found, or conflict errors.
    pub async fn update_environment(
        &self,
        subject: &PushAdminSubject,
        application_id: &str,
        environment: &str,
        command: &UpdateEnvironmentCommand,
    ) -> Result<PushEnvironmentView, PushError> {
        validate_environment(environment)?;
        let monthly_message_quota = command
            .monthly_message_quota
            .as_deref()
            .map(|value| validate_limit(value, "monthlyMessageQuota", 1_000_000_000_000))
            .transpose()?;
        let rate_limit_per_minute = command
            .rate_limit_per_minute
            .as_deref()
            .map(|value| validate_limit(value, "rateLimitPerMinute", 1_000_000))
            .transpose()?;
        let message_retention_days = command
            .message_retention_days
            .as_deref()
            .map(|value| validate_limit(value, "messageRetentionDays", 3_650))
            .transpose()?;
        if command.enabled.is_none()
            && monthly_message_quota.is_none()
            && rate_limit_per_minute.is_none()
            && message_retention_days.is_none()
        {
            return Err(PushError::bad_request(
                "at least one of enabled, monthlyMessageQuota, rateLimitPerMinute, or messageRetentionDays is required",
            ));
        }
        let scope = PushScope {
            tenant_id: subject.tenant_id,
            organization_id: subject.organization_id,
            application_id: application_id.to_string(),
            environment: environment.to_string(),
        };
        let patch = EnvironmentPatchRecord {
            enabled: command.enabled,
            monthly_message_quota,
            rate_limit_per_minute,
            message_retention_days,
            expected_version: command.expected_version.clone(),
        };
        self.store.update_environment(subject, &scope, &patch).await
    }

    /// Runs one bounded retention sweep, deleting terminal messages past their
    /// environment retention window together with deliveries and receipts.
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn purge_expired_messages(&self, batch_size: i64) -> Result<u64, PushError> {
        if !(1..=200).contains(&batch_size) {
            return Err(PushError::bad_request(
                "batchSize must be between 1 and 200",
            ));
        }
        self.store.purge_expired_messages(batch_size).await
    }

    // ------------------------------------------------------------- credentials

    /// Lists server credentials in one scope.
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn list_credentials(
        &self,
        scope: &PushScope,
    ) -> Result<Vec<PushCredentialView>, PushError> {
        scope.validate()?;
        self.store.list_credentials(scope).await
    }

    /// Creates a server key. The returned view carries the plaintext key once.
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn create_credential(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        command: &CreateCredentialCommand,
    ) -> Result<PushCredentialView, PushError> {
        scope.validate()?;
        let name = validate_name(&command.name, "name", 128)?;
        let scopes = validate_scopes(command.scopes.as_deref())?;
        let (prefix, plaintext) = new_server_key();
        let record = NewCredentialRecord {
            credential_id: new_id("cred"),
            name,
            key_prefix: prefix,
            secret_hash: sha256_hash(plaintext.as_bytes()),
            scopes,
            created_by: actor_id(subject),
        };
        let mut view = self.store.create_credential(scope, &record).await?;
        view.plaintext_key = Some(plaintext);
        Ok(view)
    }

    /// Revokes a server key.
    ///
    /// # Errors
    ///
    /// Returns not-found or conflict errors.
    pub async fn revoke_credential(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        credential_id: &str,
    ) -> Result<PushCredentialView, PushError> {
        scope.validate()?;
        self.store
            .revoke_credential(scope, credential_id, &actor_id(subject))
            .await
    }

    /// Rotates a server key: creates a new key and revokes the old one.
    ///
    /// # Errors
    ///
    /// Returns not-found, validation, or storage errors.
    pub async fn rotate_credential(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        credential_id: &str,
    ) -> Result<PushCredentialView, PushError> {
        scope.validate()?;
        let existing = self
            .store
            .list_credentials(scope)
            .await?
            .into_iter()
            .find(|item| item.credential_id == credential_id)
            .ok_or_else(|| PushError::not_found("credential not found"))?;
        if existing.status != "active" {
            return Err(PushError::conflict(
                "only an active credential can be rotated",
            ));
        }
        let (prefix, plaintext) = new_server_key();
        let record = NewCredentialRecord {
            credential_id: new_id("cred"),
            name: existing.name.clone(),
            key_prefix: prefix,
            secret_hash: sha256_hash(plaintext.as_bytes()),
            scopes: existing.scopes.clone(),
            created_by: actor_id(subject),
        };
        let created = self.store.create_credential(scope, &record).await?;
        self.store
            .revoke_credential(scope, credential_id, &actor_id(subject))
            .await?;
        let mut view = created;
        view.plaintext_key = Some(plaintext);
        Ok(view)
    }

    /// Verifies a server API key and returns its verified scope.
    ///
    /// # Errors
    ///
    /// Returns unauthorized for malformed, unknown, revoked, or mismatched keys.
    pub async fn verify_api_key(
        &self,
        raw_api_key: &str,
    ) -> Result<VerifiedPushCredential, PushError> {
        let (prefix, _) = raw_api_key
            .split_once('.')
            .ok_or_else(|| PushError::unauthorized("invalid push API key"))?;
        if !prefix.starts_with("pushsk_") {
            return Err(PushError::unauthorized("invalid push API key"));
        }
        let record = self
            .store
            .find_active_credential_by_prefix(prefix)
            .await?
            .ok_or_else(|| PushError::unauthorized("invalid push API key"))?;
        if record.status != "active"
            || !record.application_enabled
            || !record.environment_enabled
            || !secure_compare(&record.secret_hash, &sha256_hash(raw_api_key.as_bytes()))
        {
            return Err(PushError::unauthorized("invalid push API key"));
        }
        let scope = PushScope {
            tenant_id: record.tenant_id,
            organization_id: record.organization_id,
            application_id: record.application_id,
            environment: record.environment,
        };
        self.store
            .touch_credential(&scope, &record.credential_id)
            .await?;
        Ok(VerifiedPushCredential {
            scope,
            credential_id: record.credential_id,
            scopes: record.scopes,
        })
    }

    // --------------------------------------------------------- provider accounts

    /// Lists provider accounts in a scope.
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn list_provider_accounts(
        &self,
        scope: &PushScope,
        provider: Option<&str>,
    ) -> Result<Vec<PushProviderAccountView>, PushError> {
        scope.validate()?;
        let provider = provider.map(str::trim).filter(|value| !value.is_empty());
        if let Some(code) = provider {
            validate_provider(code)?;
        }
        self.store.list_provider_accounts(scope, provider).await
    }

    /// Creates a provider account after validating credentials via open-libs.
    ///
    /// # Errors
    ///
    /// Returns validation, conflict, or storage errors.
    pub async fn create_provider_account(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        command: &CreateProviderAccountCommand,
    ) -> Result<PushProviderAccountView, PushError> {
        scope.validate()?;
        let provider = validate_provider(&command.provider)?;
        let name = validate_name(&command.name, "name", 128)?;
        validate_secret_object(&command.secret)?;
        let _ = self
            .provider_factory
            .build(&provider, &command.config, &command.secret)?;
        let secret_json = serde_json::to_string(&command.secret)
            .map_err(|error| PushError::bad_request(format!("invalid secret: {error}")))?;
        let encoded = self
            .secret_codec
            .encode(&secret_context(scope, "provider_account"), &secret_json)?;
        let record = NewProviderAccountRecord {
            provider_account_id: new_id("prov"),
            provider,
            name,
            config: command.config.clone(),
            secret: encoded,
            enabled: command.enabled,
            is_default: command.is_default,
            created_by: actor_id(subject),
        };
        self.store
            .create_provider_account(subject, scope, &record)
            .await
    }

    /// Updates a provider account.
    ///
    /// # Errors
    ///
    /// Returns validation, not-found, or conflict errors.
    pub async fn update_provider_account(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        provider_account_id: &str,
        command: &UpdateProviderAccountCommand,
    ) -> Result<PushProviderAccountView, PushError> {
        scope.validate()?;
        let name = validate_name(&command.name, "name", 128)?;
        let current = self
            .store
            .get_provider_account_secret(scope, provider_account_id)
            .await?;
        let secret = if let Some(secret) = &command.secret {
            validate_secret_object(secret)?;
            let _ = self
                .provider_factory
                .build(&current.provider, &command.config, secret)?;
            Some(secret.clone())
        } else {
            let plaintext = self.secret_codec.decode(
                &secret_context(scope, "provider_account"),
                &current.secret_key_id,
                &current.secret_ciphertext,
            )?;
            let existing: Value = serde_json::from_str(&plaintext)
                .map_err(|_| PushError::unavailable("stored provider secret is invalid"))?;
            let _ = self
                .provider_factory
                .build(&current.provider, &command.config, &existing)?;
            None
        };
        let encoded = secret
            .map(|value| {
                let text = serde_json::to_string(&value)
                    .map_err(|error| PushError::bad_request(format!("invalid secret: {error}")))?;
                self.secret_codec
                    .encode(&secret_context(scope, "provider_account"), &text)
            })
            .transpose()?;
        let record = crate::domain::UpdateProviderAccountRecord {
            name,
            config: command.config.clone(),
            secret: encoded,
            enabled: command.enabled,
            is_default: command.is_default,
            expected_version: command.expected_version.clone(),
            updated_by: actor_id(subject),
        };
        self.store
            .update_provider_account(subject, scope, provider_account_id, &record)
            .await
    }

    /// Deletes a provider account.
    ///
    /// # Errors
    ///
    /// Returns not-found or conflict errors.
    pub async fn delete_provider_account(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        provider_account_id: &str,
    ) -> Result<(), PushError> {
        scope.validate()?;
        self.store
            .delete_provider_account(subject, scope, provider_account_id)
            .await
    }

    // --------------------------------------------------------------- endpoints

    /// Registers or updates a device endpoint.
    ///
    /// `owner_filter` is set by the app API to bind the endpoint to the
    /// authenticated external user; the open API passes `None`.
    ///
    /// # Errors
    ///
    /// Returns validation, forbidden, or storage errors.
    pub async fn register_endpoint(
        &self,
        scope: &PushScope,
        command: &RegisterEndpointCommand,
        owner_filter: Option<&str>,
    ) -> Result<PushEndpointView, PushError> {
        scope.validate()?;
        self.store.ensure_scope_active(scope).await?;
        let external_user_id = validate_name(&command.external_user_id, "externalUserId", 128)?;
        if let Some(owner) = owner_filter {
            if owner != external_user_id {
                return Err(PushError::forbidden(
                    "endpoint externalUserId must match the authenticated user",
                ));
            }
        }
        let device_key = validate_name(&command.device_key, "deviceKey", 192)?;
        let platform = parse_platform(&command.platform)?;
        let device_type = parse_device_type(&command.device_type)?;
        let provider = validate_provider(&command.provider)?;
        if !provider_supports(&provider, platform, device_type) {
            return Err(PushError::bad_request(format!(
                "provider `{provider}` does not support {} {} devices",
                platform.as_str(),
                device_type.as_str()
            )));
        }
        let token = command.token.trim();
        if token.is_empty() || token.len() > MAX_TOKEN_BYTES {
            return Err(PushError::bad_request(format!(
                "token must be between 1 and {MAX_TOKEN_BYTES} bytes"
            )));
        }
        let topics = validate_topics(&command.topics)?;
        let package_name =
            validate_optional_text(command.package_name.as_deref(), "packageName", 256)?;
        let locale = validate_optional_text(command.locale.as_deref(), "locale", 32)?;
        let timezone = validate_optional_text(command.timezone.as_deref(), "timezone", 64)?;
        let app_version = validate_optional_text(command.app_version.as_deref(), "appVersion", 64)?;
        let os_version = validate_optional_text(command.os_version.as_deref(), "osVersion", 96)?;
        let metadata = command.metadata.clone().unwrap_or_else(empty_object);
        if !metadata.is_object() {
            return Err(PushError::bad_request("metadata must be a JSON object"));
        }
        let existing_endpoint_id = if let Some(endpoint_id) = &command.endpoint_id {
            let existing = self.store.get_endpoint(scope, endpoint_id).await?;
            if let Some(owner) = owner_filter {
                if existing.external_user_id != owner {
                    return Err(PushError::forbidden("endpoint belongs to a different user"));
                }
            }
            Some(endpoint_id.clone())
        } else if owner_filter.is_some() {
            // App clients can only replace their own device registration.
            None
        } else {
            None
        };
        let token_hash = sha256_hash(token.as_bytes());
        let encoded_token = self
            .secret_codec
            .encode(&secret_context(scope, "endpoint_token"), token)?;
        let record = NewEndpointRecord {
            endpoint_id: existing_endpoint_id.clone().unwrap_or_else(|| new_id("ep")),
            external_user_id,
            device_key,
            platform: platform.as_str().to_string(),
            device_type: device_type.as_str().to_string(),
            provider,
            token_hash,
            token_secret: encoded_token,
            package_name,
            locale,
            timezone,
            app_version,
            os_version,
            enabled: command.enabled,
            opt_in: command.opt_in,
            topics,
            metadata,
            existing_endpoint_id,
        };
        self.store.upsert_endpoint(scope, &record).await
    }

    /// Updates endpoint preferences, topics, metadata, or token.
    ///
    /// # Errors
    ///
    /// Returns validation, forbiddden, or not-found errors.
    pub async fn update_endpoint(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
        command: &UpdateEndpointCommand,
        owner_filter: Option<&str>,
    ) -> Result<PushEndpointView, PushError> {
        scope.validate()?;
        let existing = self.store.get_endpoint(scope, endpoint_id).await?;
        if let Some(owner) = owner_filter {
            if existing.external_user_id != owner {
                return Err(PushError::forbidden("endpoint belongs to a different user"));
            }
        }
        let token = command
            .token
            .as_deref()
            .map(|token| {
                let trimmed = token.trim();
                if trimmed.is_empty() || trimmed.len() > MAX_TOKEN_BYTES {
                    return Err(PushError::bad_request(format!(
                        "token must be between 1 and {MAX_TOKEN_BYTES} bytes"
                    )));
                }
                let encoded = self
                    .secret_codec
                    .encode(&secret_context(scope, "endpoint_token"), trimmed)?;
                Ok((sha256_hash(trimmed.as_bytes()), encoded))
            })
            .transpose()?;
        let topics = command.topics.as_deref().map(validate_topics).transpose()?;
        let patch = EndpointPatchRecord {
            token,
            enabled: command.enabled,
            opt_in: command.opt_in,
            topics,
            locale: validate_optional_text(command.locale.as_deref(), "locale", 32)?,
            timezone: validate_optional_text(command.timezone.as_deref(), "timezone", 64)?,
            app_version: validate_optional_text(command.app_version.as_deref(), "appVersion", 64)?,
            os_version: validate_optional_text(command.os_version.as_deref(), "osVersion", 96)?,
        };
        self.store.update_endpoint(scope, endpoint_id, &patch).await
    }

    /// Loads one endpoint.
    ///
    /// # Errors
    ///
    /// Returns not-found for unknown or out-of-scope endpoints.
    pub async fn get_endpoint(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
    ) -> Result<PushEndpointView, PushError> {
        scope.validate()?;
        self.store.get_endpoint(scope, endpoint_id).await
    }

    /// Lists endpoints.
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn list_endpoints(
        &self,
        scope: &PushScope,
        page: i64,
        page_size: i64,
        filter: &EndpointFilter,
    ) -> Result<PushPage<PushEndpointView>, PushError> {
        scope.validate()?;
        validate_page(page, page_size)?;
        self.store
            .list_endpoints(scope, page, page_size, filter)
            .await
    }

    /// Unregisters an endpoint.
    ///
    /// # Errors
    ///
    /// Returns forbidden or not-found errors.
    pub async fn unregister_endpoint(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
        owner_filter: Option<&str>,
    ) -> Result<(), PushError> {
        scope.validate()?;
        if let Some(owner) = owner_filter {
            let existing = self.store.get_endpoint(scope, endpoint_id).await?;
            if existing.external_user_id != owner {
                return Err(PushError::forbidden("endpoint belongs to a different user"));
            }
        }
        self.store
            .unregister_endpoint(scope, endpoint_id, owner_filter)
            .await
    }

    // ---------------------------------------------------------------- templates

    /// Lists templates.
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn list_templates(
        &self,
        scope: &PushScope,
        page: i64,
        page_size: i64,
        query: Option<&str>,
    ) -> Result<PushPage<PushTemplateView>, PushError> {
        scope.validate()?;
        validate_page(page, page_size)?;
        self.store
            .list_templates(scope, page, page_size, query)
            .await
    }

    /// Creates a template.
    ///
    /// # Errors
    ///
    /// Returns validation, conflict, or storage errors.
    pub async fn create_template(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        command: &CreateTemplateCommand,
    ) -> Result<PushTemplateView, PushError> {
        scope.validate()?;
        let template_code = validate_template_code(&command.template_code)?;
        let name = validate_name(&command.name, "name", 128)?;
        let title_template =
            validate_optional_text(command.title_template.as_deref(), "titleTemplate", 256)?;
        let body_template =
            validate_optional_text(command.body_template.as_deref(), "bodyTemplate", 4096)?;
        let status = validate_template_status(&command.status)?;
        validate_template_options(&command.default_options)?;
        let record = NewTemplateRecord {
            template_id: new_id("tpl"),
            template_code,
            name,
            title_template,
            body_template,
            default_options: command.default_options.clone(),
            status,
            created_by: actor_id(subject),
        };
        self.store.create_template(scope, &record).await
    }

    /// Updates a template.
    ///
    /// # Errors
    ///
    /// Returns validation, not-found, or conflict errors.
    pub async fn update_template(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        template_id: &str,
        command: &UpdateTemplateCommand,
    ) -> Result<PushTemplateView, PushError> {
        scope.validate()?;
        let name = validate_name(&command.name, "name", 128)?;
        let title_template =
            validate_optional_text(command.title_template.as_deref(), "titleTemplate", 256)?;
        let body_template =
            validate_optional_text(command.body_template.as_deref(), "bodyTemplate", 4096)?;
        let status = validate_template_status(&command.status)?;
        validate_template_options(&command.default_options)?;
        let record = crate::domain::UpdateTemplateRecord {
            name,
            title_template,
            body_template,
            default_options: command.default_options.clone(),
            status,
            expected_version: command.expected_version.clone(),
            updated_by: actor_id(subject),
        };
        self.store
            .update_template(scope, template_id, &record)
            .await
    }

    /// Deletes a template.
    ///
    /// # Errors
    ///
    /// Returns not-found or conflict errors.
    pub async fn delete_template(
        &self,
        scope: &PushScope,
        template_id: &str,
    ) -> Result<(), PushError> {
        scope.validate()?;
        self.store.delete_template(scope, template_id).await
    }

    // ----------------------------------------------------------------- messages

    /// Sends (or schedules) a message and synchronously dispatches immediate
    /// fan-out with bounded concurrency. Repeating the same idempotency key
    /// returns the original message.
    ///
    /// # Errors
    ///
    /// Returns validation, not-found, conflict, or storage errors.
    pub async fn send_message(
        &self,
        scope: &PushScope,
        command: &SendMessageCommand,
        idempotency_key: &str,
        source: &str,
        actor: &str,
    ) -> Result<PushMessageView, PushError> {
        scope.validate()?;
        if idempotency_key.len() < 8 || idempotency_key.len() > 256 {
            return Err(PushError::bad_request(
                "Idempotency-Key must be between 8 and 256 characters",
            ));
        }
        self.store.ensure_scope_active(scope).await?;
        if let Some(existing) = self
            .store
            .get_message_by_idempotency(scope, idempotency_key)
            .await?
        {
            return Ok(existing);
        }

        let template = match command
            .template_code
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(code) => {
                let template = self.store.get_template_by_code(scope, code).await?;
                if template.status != "active" {
                    return Err(PushError::bad_request(format!(
                        "template `{code}` is not active"
                    )));
                }
                Some(template)
            }
            None => None,
        };
        let (title, body, mut options) = render_message(command, template.as_ref())?;
        validate_target(&command.target)?;
        options = validate_options(options)?;
        let scheduled_at = options
            .scheduled_at
            .as_deref()
            .map(parse_scheduled_at)
            .transpose()?;
        let is_scheduled = scheduled_at
            .as_ref()
            .is_some_and(|scheduled| *scheduled > Utc::now());
        let target_value = serde_json::to_value(&command.target)
            .map_err(|error| PushError::bad_request(format!("invalid target: {error}")))?;
        let options_value = serde_json::to_value(&options)
            .map_err(|error| PushError::bad_request(format!("invalid options: {error}")))?;
        let endpoints = if is_scheduled {
            Vec::new()
        } else {
            self.store
                .resolve_endpoints(scope, &command.target, MAX_FANOUT_ENDPOINTS)
                .await?
        };
        let message_id = new_id("msg");
        let (status, failure_code, failure_message) = if is_scheduled {
            ("scheduled", None, None)
        } else if endpoints.is_empty() {
            (
                "failed",
                Some("no_active_targets".to_string()),
                Some("no active endpoint matches the target".to_string()),
            )
        } else {
            ("queued", None, None)
        };
        let deliveries: Vec<NewDeliveryRecord> = endpoints
            .iter()
            .map(|endpoint| NewDeliveryRecord {
                delivery_id: new_id("dlv"),
                message_id: message_id.clone(),
                endpoint_id: endpoint.endpoint_id.clone(),
                external_user_id: endpoint.external_user_id.clone(),
                provider: endpoint.provider.clone(),
            })
            .collect();
        let record = NewMessageRecord {
            message_id: message_id.clone(),
            message_key: new_id("push"),
            idempotency_key: idempotency_key.to_string(),
            source: source.to_string(),
            title: title.clone(),
            body: body.clone(),
            data: command.data.clone(),
            options: options_value,
            target: target_value,
            target_type: command.target.kind().to_string(),
            template_code: command
                .template_code
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
            status: status.to_string(),
            scheduled_at: options.scheduled_at.clone(),
            failure_code,
            failure_message,
            created_by: actor.to_string(),
        };
        let created = match self.store.create_message(scope, &record, &deliveries).await {
            Ok(view) => view,
            Err(error) if error.kind() == crate::error::PushErrorKind::Conflict => {
                return self
                    .store
                    .get_message_by_idempotency(scope, idempotency_key)
                    .await?
                    .ok_or(error);
            }
            Err(error) => return Err(error),
        };
        if is_scheduled || endpoints.is_empty() {
            return Ok(created);
        }

        let notification = build_notification(title, body, command.data.clone(), &options)?;
        let endpoints_by_id: HashMap<String, EndpointDeliveryRecord> = endpoints
            .into_iter()
            .map(|endpoint| (endpoint.endpoint_id.clone(), endpoint))
            .collect();
        let concurrency = 8usize;
        let results = stream::iter(deliveries.into_iter().filter_map(|delivery| {
            let endpoint = endpoints_by_id.get(&delivery.endpoint_id).cloned();
            endpoint.map(|endpoint| (delivery, endpoint))
        }))
        .map(|(delivery, endpoint)| {
            let store = self.store.clone();
            let codec = self.secret_codec.clone();
            let factory = self.provider_factory.clone();
            let scope = scope.clone();
            let notification = notification.clone();
            async move {
                dispatch_delivery(
                    store,
                    codec,
                    factory,
                    scope,
                    delivery,
                    endpoint,
                    notification,
                )
                .await
            }
        })
        .buffer_unordered(concurrency)
        .collect::<Vec<_>>()
        .await;
        for result in results {
            result?;
        }
        let view = self
            .store
            .refresh_message_counters(scope, &message_id)
            .await?;
        let sent: i64 = view.sent_count.parse().unwrap_or(0);
        let failed: i64 = view.failed_count.parse().unwrap_or(0);
        if sent > 0 {
            self.store
                .increment_usage(scope, "delivery.sent", sent)
                .await?;
        }
        if failed > 0 {
            self.store
                .increment_usage(scope, "delivery.failed", failed)
                .await?;
        }
        Ok(view)
    }

    /// Loads one message.
    ///
    /// # Errors
    ///
    /// Returns not-found for unknown messages.
    pub async fn get_message(
        &self,
        scope: &PushScope,
        message_id: &str,
    ) -> Result<PushMessageView, PushError> {
        scope.validate()?;
        self.store.get_message(scope, message_id).await
    }

    /// Lists messages.
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn list_messages(
        &self,
        scope: &PushScope,
        page: i64,
        page_size: i64,
        filter: &MessageFilter,
    ) -> Result<PushPage<PushMessageView>, PushError> {
        scope.validate()?;
        validate_page(page, page_size)?;
        self.store
            .list_messages(scope, page, page_size, filter)
            .await
    }

    /// Lists deliveries of one message.
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn list_deliveries(
        &self,
        scope: &PushScope,
        message_id: &str,
        page: i64,
        page_size: i64,
    ) -> Result<PushPage<PushDeliveryView>, PushError> {
        scope.validate()?;
        validate_page(page, page_size)?;
        self.store
            .list_deliveries(scope, message_id, page, page_size)
            .await
    }

    /// Cancels a message.
    ///
    /// # Errors
    ///
    /// Returns not-found or conflict errors.
    pub async fn cancel_message(
        &self,
        scope: &PushScope,
        message_id: &str,
    ) -> Result<PushMessageView, PushError> {
        scope.validate()?;
        self.store.cancel_message(scope, message_id).await
    }

    /// Records a client delivery/read receipt.
    ///
    /// # Errors
    ///
    /// Returns validation or not-found errors.
    pub async fn record_receipt(
        &self,
        scope: &PushScope,
        command: &RecordReceiptCommand,
        owner_filter: Option<&str>,
    ) -> Result<(), PushError> {
        scope.validate()?;
        self.store.ensure_scope_active(scope).await?;
        let message_id = validate_name(&command.message_id, "messageId", 64)?;
        let event_type = match command.event_type.trim().to_ascii_lowercase().as_str() {
            "delivered" => "delivered",
            "opened" => "opened",
            "clicked" => "clicked",
            other => {
                return Err(PushError::bad_request(format!(
                    "eventType must be one of: delivered, opened, clicked (found `{other}`)"
                )));
            }
        };
        let endpoint_id = validate_optional_text(command.endpoint_id.as_deref(), "endpointId", 64)?;
        let delivery_id = validate_optional_text(command.delivery_id.as_deref(), "deliveryId", 64)?;
        if delivery_id.is_none() && endpoint_id.is_none() {
            return Err(PushError::bad_request(
                "deliveryId or endpointId is required",
            ));
        }
        if let Some(owner) = owner_filter {
            if endpoint_id.is_none() {
                return Err(PushError::forbidden(
                    "app receipts require endpointId of the authenticated device",
                ));
            }
            let endpoint = self
                .store
                .get_endpoint(scope, endpoint_id.as_deref().unwrap_or_default())
                .await?;
            if endpoint.external_user_id != owner {
                return Err(PushError::forbidden(
                    "receipt endpoint belongs to a different user",
                ));
            }
        }
        let record = NewReceiptRecord {
            receipt_id: new_id("rcpt"),
            message_id,
            delivery_id: delivery_id.unwrap_or_default(),
            endpoint_id: endpoint_id.unwrap_or_default(),
            event_type: event_type.to_string(),
            external_user_id: owner_filter.map(str::to_string),
            payload: json!({"source": "client"}),
        };
        let inserted = self.store.record_receipt(scope, &record).await?;
        if !inserted {
            return Ok(());
        }
        self.store
            .refresh_message_counters(scope, &record.message_id)
            .await?;
        let metric = if event_type == "delivered" {
            "delivery.delivered"
        } else {
            "delivery.opened"
        };
        self.store.increment_usage(scope, metric, 1).await?;
        Ok(())
    }

    // --------------------------------------------------------- usage/dashboard

    /// Reads usage counters for a period (`YYYY-MM`, default current month).
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn get_usage(
        &self,
        scope: &PushScope,
        period: Option<&str>,
    ) -> Result<PushUsageView, PushError> {
        scope.validate()?;
        let period = period
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(validate_period)
            .transpose()?
            .unwrap_or_else(current_period);
        self.store.get_usage(scope, &period).await
    }

    /// Builds a monthly usage export with per-day activity for billing.
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn export_usage(
        &self,
        scope: &PushScope,
        period: Option<&str>,
    ) -> Result<crate::domain::PushUsageExportView, PushError> {
        scope.validate()?;
        let period = period
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(validate_period)
            .transpose()?
            .unwrap_or_else(current_period);
        self.store.usage_export(scope, &period).await
    }

    /// Reads the dashboard for one scope.
    ///
    /// # Errors
    ///
    /// Returns validation or storage errors.
    pub async fn dashboard(
        &self,
        scope: &PushScope,
        days: Option<i64>,
    ) -> Result<PushDashboardView, PushError> {
        scope.validate()?;
        let days = days.unwrap_or(30);
        if !(1..=365).contains(&days) {
            return Err(PushError::bad_request("days must be between 1 and 365"));
        }
        self.store.dashboard(scope, days).await
    }
}

fn credential_field_view(field: &PushCredentialField) -> PushCredentialFieldView {
    PushCredentialFieldView {
        key: field.key.to_string(),
        required: field.required,
        secret: field.secret,
        description: field.description.to_string(),
    }
}

fn actor_id(subject: &PushAdminSubject) -> String {
    subject
        .operator_id
        .map(|value| value.to_string())
        .unwrap_or_else(|| "system".to_string())
}

fn new_id(prefix: &str) -> String {
    format!("{prefix}_{}", uuid().replace('-', ""))
}

fn new_app_key() -> String {
    format!("pk_{}", &uuid().replace('-', "")[..20])
}

fn new_server_key() -> (String, String) {
    let first = uuid().replace('-', "");
    let second = uuid().replace('-', "");
    let prefix = format!("pushsk_{}", &first[..12]);
    let secret = format!("{first}{second}");
    let plaintext = format!("{prefix}.{secret}");
    (prefix, plaintext)
}

fn secret_context(scope: &PushScope, purpose: &str) -> PushSecretContext {
    PushSecretContext {
        tenant_id: scope.tenant_id,
        organization_id: scope.organization_id,
        application_id: scope.application_id.clone(),
        environment: scope.environment.clone(),
        purpose: purpose.to_string(),
    }
}

fn validate_limit(value: &str, field: &str, max: i64) -> Result<i64, PushError> {
    let trimmed = value.trim();
    let parsed = trimmed
        .parse::<i64>()
        .map_err(|_| PushError::bad_request(format!("{field} must be a decimal int64 string")))?;
    if !(0..=max).contains(&parsed) {
        return Err(PushError::bad_request(format!(
            "{field} must be between 0 and {max}"
        )));
    }
    Ok(parsed)
}

fn validate_page(page: i64, page_size: i64) -> Result<(), PushError> {
    if page < 1 {
        return Err(PushError::bad_request("page must be at least 1"));
    }
    if !(1..=200).contains(&page_size) {
        return Err(PushError::bad_request(
            "page_size must be between 1 and 200",
        ));
    }
    Ok(())
}

fn validate_name(value: &str, field: &str, max: usize) -> Result<String, PushError> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.chars().count() > max {
        return Err(PushError::bad_request(format!(
            "{field} must be between 1 and {max} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn validate_optional_text(
    value: Option<&str>,
    field: &str,
    max: usize,
) -> Result<Option<String>, PushError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > max {
        return Err(PushError::bad_request(format!(
            "{field} must be at most {max} characters"
        )));
    }
    Ok(Some(trimmed.to_string()))
}

fn validate_scopes(scopes: Option<&[String]>) -> Result<Vec<String>, PushError> {
    let Some(scopes) = scopes else {
        return Ok(DEFAULT_SCOPES
            .iter()
            .map(|scope| (*scope).to_string())
            .collect());
    };
    if scopes.is_empty() || scopes.len() > 16 {
        return Err(PushError::bad_request(
            "scopes must contain between 1 and 16 values",
        ));
    }
    let mut seen = HashSet::new();
    let mut result = Vec::with_capacity(scopes.len());
    for scope in scopes {
        let trimmed = scope.trim();
        if trimmed.is_empty()
            || trimmed.len() > 64
            || !trimmed.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | ':' | '-')
            })
        {
            return Err(PushError::bad_request(format!(
                "invalid credential scope `{trimmed}`"
            )));
        }
        if seen.insert(trimmed.to_string()) {
            result.push(trimmed.to_string());
        }
    }
    Ok(result)
}

fn validate_provider(value: &str) -> Result<String, PushError> {
    let normalized = value.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return Err(PushError::bad_request("provider is required"));
    }
    if sdkwork_open::push::provider_descriptor(&normalized).is_none() {
        return Err(PushError::bad_request(format!(
            "unsupported push provider `{normalized}`"
        )));
    }
    Ok(normalized)
}

fn validate_secret_object(secret: &Value) -> Result<(), PushError> {
    if !secret.is_object() {
        return Err(PushError::bad_request("secret must be a JSON object"));
    }
    Ok(())
}

fn parse_platform(value: &str) -> Result<PushPlatform, PushError> {
    PushPlatform::parse(value)
        .ok_or_else(|| PushError::bad_request(format!("unsupported platform `{}`", value.trim())))
}

fn parse_device_type(value: &str) -> Result<PushDeviceType, PushError> {
    PushDeviceType::parse(value)
        .ok_or_else(|| PushError::bad_request(format!("unsupported deviceType `{}`", value.trim())))
}

fn validate_topics(topics: &[String]) -> Result<Vec<String>, PushError> {
    if topics.len() > MAX_TOPICS_PER_ENDPOINT {
        return Err(PushError::bad_request(format!(
            "topics must contain at most {MAX_TOPICS_PER_ENDPOINT} values"
        )));
    }
    let mut seen = HashSet::new();
    let mut result = Vec::with_capacity(topics.len());
    for topic in topics {
        let trimmed = topic.trim();
        if trimmed.is_empty()
            || trimmed.len() > 64
            || !trimmed.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | ':' | '-')
            })
        {
            return Err(PushError::bad_request(format!(
                "invalid topic `{trimmed}`; topics are 1-64 characters of letters, digits, `_`, `.`, `:`, `-`"
            )));
        }
        if seen.insert(trimmed.to_string()) {
            result.push(trimmed.to_string());
        }
    }
    Ok(result)
}

fn validate_target(target: &PushTargetSpec) -> Result<(), PushError> {
    match target {
        PushTargetSpec::All => Ok(()),
        PushTargetSpec::User { value } => {
            validate_name(value, "target.value", 128)?;
            Ok(())
        }
        PushTargetSpec::Users { values } => validate_value_list(values, "target.values"),
        PushTargetSpec::Topic { value } => {
            let trimmed = value.trim();
            if trimmed.is_empty()
                || trimmed.len() > 64
                || !trimmed.chars().all(|character| {
                    character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | ':' | '-')
                })
            {
                return Err(PushError::bad_request(
                    "target.value must be a valid topic (1-64 characters)",
                ));
            }
            Ok(())
        }
        PushTargetSpec::Device { value } => {
            validate_name(value, "target.value", 128)?;
            Ok(())
        }
        PushTargetSpec::Devices { values } => validate_value_list(values, "target.values"),
    }
}

fn validate_value_list(values: &[String], field: &str) -> Result<(), PushError> {
    if values.is_empty() || values.len() > 1000 {
        return Err(PushError::bad_request(format!(
            "{field} must contain between 1 and 1000 values"
        )));
    }
    let mut seen = HashSet::new();
    for value in values {
        validate_name(value, field, 128)?;
        if !seen.insert(value.trim()) {
            return Err(PushError::bad_request(format!(
                "{field} contains duplicate values"
            )));
        }
    }
    Ok(())
}

fn validate_template_code(value: &str) -> Result<String, PushError> {
    let trimmed = value.trim();
    if trimmed.is_empty()
        || trimmed.len() > 64
        || !trimmed.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(character, '_' | '.' | '-')
        })
    {
        return Err(PushError::bad_request(
            "templateCode must be 1-64 lowercase letters, digits, `_`, `.` or `-`",
        ));
    }
    Ok(trimmed.to_string())
}

fn validate_template_status(value: &str) -> Result<String, PushError> {
    match value.trim() {
        "draft" | "active" | "disabled" => Ok(value.trim().to_string()),
        other => Err(PushError::bad_request(format!(
            "status must be one of: draft, active, disabled (found `{other}`)"
        ))),
    }
}

fn validate_template_options(value: &Value) -> Result<(), PushError> {
    if !value.is_object() {
        return Err(PushError::bad_request(
            "defaultOptions must be a JSON object",
        ));
    }
    let options: PushOptions = serde_json::from_value(value.clone())
        .map_err(|error| PushError::bad_request(format!("invalid defaultOptions: {error}")))?;
    let _ = validate_options(options)?;
    Ok(())
}

fn validate_options(options: PushOptions) -> Result<PushOptions, PushError> {
    if let Some(ttl) = options.ttl_seconds {
        if ttl > 2_592_000 {
            return Err(PushError::bad_request(
                "options.ttlSeconds must be at most 2592000 (30 days)",
            ));
        }
    }
    if let Some(priority) = &options.priority {
        match priority.trim() {
            "low" | "normal" | "high" | "urgent" => {}
            other => {
                return Err(PushError::bad_request(format!(
                    "options.priority must be one of: low, normal, high, urgent (found `{other}`)"
                )));
            }
        }
    }
    for (field, value, max) in [
        ("options.sound", options.sound.as_deref(), 128),
        ("options.imageUrl", options.image_url.as_deref(), 1024),
        ("options.clickAction", options.click_action.as_deref(), 1024),
        ("options.category", options.category.as_deref(), 64),
        ("options.threadId", options.thread_id.as_deref(), 128),
        ("options.collapseKey", options.collapse_key.as_deref(), 64),
    ] {
        if let Some(value) = value {
            if value.chars().count() > max {
                return Err(PushError::bad_request(format!(
                    "{field} must be at most {max} characters"
                )));
            }
        }
    }
    if let Some(scheduled) = &options.scheduled_at {
        validate_name(scheduled, "options.scheduledAt", 40)?;
    }
    Ok(options)
}

fn parse_scheduled_at(value: &str) -> Result<DateTime<Utc>, PushError> {
    DateTime::parse_from_rfc3339(value.trim())
        .map(|parsed| parsed.with_timezone(&Utc))
        .map_err(|_| PushError::bad_request("options.scheduledAt must be an RFC 3339 timestamp"))
}

fn render_message(
    command: &SendMessageCommand,
    template: Option<&PushTemplateView>,
) -> Result<(Option<String>, Option<String>, PushOptions), PushError> {
    let mut options = PushOptions::default();
    if let Some(template) = template {
        options = serde_json::from_value(template.default_options.clone()).map_err(|error| {
            PushError::bad_request(format!("invalid template options: {error}"))
        })?;
    }
    merge_options(&mut options, &command.options);
    let title = match template.and_then(|item| item.title_template.as_deref()) {
        Some(pattern) => Some(render_template(pattern, &command.variables)?),
        None => command.title.clone(),
    }
    .map(|value| value.trim().to_string())
    .filter(|value| !value.is_empty());
    let body = match template.and_then(|item| item.body_template.as_deref()) {
        Some(pattern) => Some(render_template(pattern, &command.variables)?),
        None => command.body.clone(),
    }
    .map(|value| value.trim().to_string())
    .filter(|value| !value.is_empty());
    if title.is_none() && body.is_none() && !options.silent {
        return Err(PushError::bad_request(
            "title or body is required unless options.silent is true",
        ));
    }
    if let Some(title) = &title {
        if title.chars().count() > 256 {
            return Err(PushError::bad_request(
                "title must be at most 256 characters",
            ));
        }
    }
    if let Some(body) = &body {
        if body.chars().count() > 4096 {
            return Err(PushError::bad_request(
                "body must be at most 4096 characters",
            ));
        }
    }
    Ok((title, body, options))
}

fn merge_options(target: &mut PushOptions, source: &PushOptions) {
    if source.badge.is_some() {
        target.badge = source.badge;
    }
    if source.sound.is_some() {
        target.sound = source.sound.clone();
    }
    if source.image_url.is_some() {
        target.image_url = source.image_url.clone();
    }
    if source.click_action.is_some() {
        target.click_action = source.click_action.clone();
    }
    if source.category.is_some() {
        target.category = source.category.clone();
    }
    if source.thread_id.is_some() {
        target.thread_id = source.thread_id.clone();
    }
    if source.ttl_seconds.is_some() {
        target.ttl_seconds = source.ttl_seconds;
    }
    if source.collapse_key.is_some() {
        target.collapse_key = source.collapse_key.clone();
    }
    if source.scheduled_at.is_some() {
        target.scheduled_at = source.scheduled_at.clone();
    }
    if source.priority.is_some() {
        target.priority = source.priority.clone();
    }
    if source.silent {
        target.silent = true;
    }
}

fn render_template(
    pattern: &str,
    variables: &BTreeMap<String, String>,
) -> Result<String, PushError> {
    let mut output = String::with_capacity(pattern.len());
    let mut rest = pattern;
    while let Some(start) = rest.find("{{") {
        output.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            return Err(PushError::bad_request(
                "template contains an unterminated `{{` placeholder",
            ));
        };
        let key = after[..end].trim();
        let value = variables.get(key).ok_or_else(|| {
            PushError::bad_request(format!("template variable `{key}` is required"))
        })?;
        output.push_str(value);
        rest = &after[end + 2..];
    }
    output.push_str(rest);
    Ok(output)
}

fn build_notification(
    title: Option<String>,
    body: Option<String>,
    data: BTreeMap<String, String>,
    options: &PushOptions,
) -> Result<PushNotification, PushError> {
    let priority = match options.priority.as_deref().unwrap_or("normal") {
        "low" => PushPriority::Low,
        "normal" => PushPriority::Normal,
        "high" => PushPriority::High,
        "urgent" => PushPriority::Urgent,
        _ => PushPriority::Normal,
    };
    Ok(PushNotification {
        title,
        body,
        subtitle: None,
        sound: options.sound.clone(),
        badge: options.badge,
        image_url: options.image_url.clone(),
        click_action: options.click_action.clone(),
        category: options.category.clone(),
        thread_id: options.thread_id.clone(),
        data,
        silent: options.silent,
        priority,
        ttl_seconds: options.ttl_seconds,
        collapse_key: options.collapse_key.clone(),
        scheduled_at_unix: None,
    })
}

async fn dispatch_delivery(
    store: Arc<dyn PushStore>,
    codec: Arc<dyn PushSecretCodec>,
    factory: Arc<dyn PushProviderFactory>,
    scope: PushScope,
    delivery: NewDeliveryRecord,
    endpoint: EndpointDeliveryRecord,
    notification: PushNotification,
) -> Result<(), PushError> {
    worker::dispatch_inline_delivery(
        store,
        codec,
        factory,
        scope,
        delivery.delivery_id,
        endpoint,
        notification,
    )
    .await
}

fn validate_period(value: &str) -> Result<String, PushError> {
    let trimmed = value.trim();
    let valid = trimmed.len() == 7
        && trimmed.as_bytes()[4] == b'-'
        && trimmed[..4]
            .chars()
            .all(|character| character.is_ascii_digit())
        && trimmed[5..]
            .chars()
            .all(|character| character.is_ascii_digit())
        && (1..=12).contains(&trimmed[5..].parse::<u32>().unwrap_or(0));
    if !valid {
        return Err(PushError::bad_request("period must use YYYY-MM format"));
    }
    Ok(trimmed.to_string())
}

fn current_period() -> String {
    let now = Utc::now();
    format!("{:04}-{:02}", now.year(), now.month())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;
    use crate::domain::PushTemplateView;

    #[test]
    fn renders_template_variables_and_rejects_missing_ones() {
        let mut variables = BTreeMap::new();
        variables.insert("name".to_string(), "Ada".to_string());
        assert_eq!(
            render_template("Hello {{ name }}!", &variables).expect("render"),
            "Hello Ada!"
        );
        assert!(render_template("Hello {{missing}}", &variables)
            .expect_err("missing variable")
            .message()
            .contains("missing"));
        assert!(render_template("Hello {{name", &variables).is_err());
    }

    #[test]
    fn template_message_merges_default_options() {
        let template = PushTemplateView {
            template_id: "tpl_1".to_string(),
            template_code: "order_paid".to_string(),
            name: "Order paid".to_string(),
            title_template: Some("Order {{id}} paid".to_string()),
            body_template: Some("Amount {{amount}}".to_string()),
            default_options: json!({"sound": "default", "badge": 1, "silent": false}),
            status: "active".to_string(),
            created_at: String::new(),
            updated_at: String::new(),
            version: "0".to_string(),
        };
        let mut variables = BTreeMap::new();
        variables.insert("id".to_string(), "42".to_string());
        variables.insert("amount".to_string(), "9.99".to_string());
        let command = SendMessageCommand {
            template_code: Some("order_paid".to_string()),
            variables,
            title: None,
            body: None,
            data: BTreeMap::new(),
            target: PushTargetSpec::User {
                value: "user:1".to_string(),
            },
            options: PushOptions {
                ttl_seconds: Some(60),
                priority: Some("high".to_string()),
                ..PushOptions::default()
            },
        };
        let (title, body, options) =
            render_message(&command, Some(&template)).expect("render message");
        assert_eq!(title.as_deref(), Some("Order 42 paid"));
        assert_eq!(body.as_deref(), Some("Amount 9.99"));
        assert_eq!(options.sound.as_deref(), Some("default"));
        assert_eq!(options.badge, Some(1));
        assert_eq!(options.ttl_seconds, Some(60));
        assert_eq!(options.priority.as_deref(), Some("high"));
    }

    #[test]
    fn target_validation_caps_fanout_lists() {
        let too_many = PushTargetSpec::Users {
            values: (0..1001).map(|index| format!("user-{index}")).collect(),
        };
        assert!(validate_target(&too_many).is_err());
        let duplicate = PushTargetSpec::Devices {
            values: vec!["a".to_string(), "a".to_string()],
        };
        assert!(validate_target(&duplicate).is_err());
        assert!(validate_target(&PushTargetSpec::All).is_ok());
    }

    #[test]
    fn validates_environment_limits() {
        assert_eq!(validate_limit("0", "limit", 100).expect("zero"), 0);
        assert_eq!(validate_limit(" 42 ", "limit", 100).expect("spaced"), 42);
        assert!(validate_limit("-1", "limit", 100).is_err());
        assert!(validate_limit("101", "limit", 100).is_err());
        assert!(validate_limit("1.5", "limit", 100).is_err());
    }

    #[test]
    fn provider_catalog_exposes_official_adapters() {
        let factory = OpenLibsPushProviderFactory::with_transport(std::sync::Arc::new(
            sdkwork_open::core::test_support::MockTransport::new(),
        ));
        let service = PushService::new(
            // The catalog method never touches the store; an unreachable fake is
            // supplied through the test module below.
            std::sync::Arc::new(UnusedStore),
            std::sync::Arc::new(AesGcmPushSecretCodec::new("test", b"secret")),
            std::sync::Arc::new(factory),
        );
        let codes: Vec<String> = service
            .provider_catalog()
            .into_iter()
            .map(|item| item.code)
            .collect();
        for expected in [
            "apns",
            "fcm",
            "hms",
            "xiaomi",
            "oppo",
            "vivo",
            "honor",
            "meizu",
            "web_push",
            "wns",
            "amazon_sns",
            "aliyun_push",
        ] {
            assert!(
                codes.iter().any(|code| code == expected),
                "missing {expected}"
            );
        }
    }

    struct UnusedStore;

    #[async_trait::async_trait]
    impl PushStore for UnusedStore {
        async fn ensure_scope_active(&self, _scope: &PushScope) -> Result<(), PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn list_applications(
            &self,
            _: &PushAdminSubject,
            _: i64,
            _: i64,
            _: Option<&str>,
        ) -> Result<PushPage<PushApplicationView>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn get_application(
            &self,
            _: i64,
            _: i64,
            _: &str,
        ) -> Result<PushApplicationView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn create_application(
            &self,
            _: &PushAdminSubject,
            _: &NewApplicationRecord,
        ) -> Result<PushApplicationView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn update_application(
            &self,
            _: &PushAdminSubject,
            _: i64,
            _: i64,
            _: &str,
            _: &ApplicationPatchRecord,
        ) -> Result<PushApplicationView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn list_environments(
            &self,
            _: i64,
            _: i64,
            _: &str,
        ) -> Result<Vec<PushEnvironmentView>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn update_environment(
            &self,
            _: &PushAdminSubject,
            _: &PushScope,
            _: &EnvironmentPatchRecord,
        ) -> Result<PushEnvironmentView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn list_credentials(
            &self,
            _: &PushScope,
        ) -> Result<Vec<PushCredentialView>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn create_credential(
            &self,
            _: &PushScope,
            _: &NewCredentialRecord,
        ) -> Result<PushCredentialView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn revoke_credential(
            &self,
            _: &PushScope,
            _: &str,
            _: &str,
        ) -> Result<PushCredentialView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn find_active_credential_by_prefix(
            &self,
            _: &str,
        ) -> Result<Option<crate::domain::CredentialAuthRecord>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn touch_credential(&self, _: &PushScope, _: &str) -> Result<(), PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn list_provider_accounts(
            &self,
            _: &PushScope,
            _: Option<&str>,
        ) -> Result<Vec<PushProviderAccountView>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn get_provider_account_secret(
            &self,
            _: &PushScope,
            _: &str,
        ) -> Result<crate::domain::ProviderAccountSecretRecord, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn create_provider_account(
            &self,
            _: &PushAdminSubject,
            _: &PushScope,
            _: &NewProviderAccountRecord,
        ) -> Result<PushProviderAccountView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn update_provider_account(
            &self,
            _: &PushAdminSubject,
            _: &PushScope,
            _: &str,
            _: &crate::domain::UpdateProviderAccountRecord,
        ) -> Result<PushProviderAccountView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn delete_provider_account(
            &self,
            _: &PushAdminSubject,
            _: &PushScope,
            _: &str,
        ) -> Result<(), PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn find_provider_account_for_delivery(
            &self,
            _: &PushScope,
            _: &str,
        ) -> Result<Option<crate::domain::ProviderAccountSecretRecord>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn upsert_endpoint(
            &self,
            _: &PushScope,
            _: &NewEndpointRecord,
        ) -> Result<PushEndpointView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn update_endpoint(
            &self,
            _: &PushScope,
            _: &str,
            _: &EndpointPatchRecord,
        ) -> Result<PushEndpointView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn get_endpoint(
            &self,
            _: &PushScope,
            _: &str,
        ) -> Result<PushEndpointView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn list_endpoints(
            &self,
            _: &PushScope,
            _: i64,
            _: i64,
            _: &EndpointFilter,
        ) -> Result<PushPage<PushEndpointView>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn unregister_endpoint(
            &self,
            _: &PushScope,
            _: &str,
            _: Option<&str>,
        ) -> Result<(), PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn invalidate_endpoint(&self, _: &PushScope, _: &str) -> Result<(), PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn resolve_endpoints(
            &self,
            _: &PushScope,
            _: &PushTargetSpec,
            _: i64,
        ) -> Result<Vec<EndpointDeliveryRecord>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn get_endpoint_delivery(
            &self,
            _: &PushScope,
            _: &str,
        ) -> Result<EndpointDeliveryRecord, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn list_templates(
            &self,
            _: &PushScope,
            _: i64,
            _: i64,
            _: Option<&str>,
        ) -> Result<PushPage<PushTemplateView>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn get_template_by_code(
            &self,
            _: &PushScope,
            _: &str,
        ) -> Result<PushTemplateView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn create_template(
            &self,
            _: &PushScope,
            _: &NewTemplateRecord,
        ) -> Result<PushTemplateView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn update_template(
            &self,
            _: &PushScope,
            _: &str,
            _: &crate::domain::UpdateTemplateRecord,
        ) -> Result<PushTemplateView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn delete_template(&self, _: &PushScope, _: &str) -> Result<(), PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn get_message(&self, _: &PushScope, _: &str) -> Result<PushMessageView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn get_message_by_idempotency(
            &self,
            _: &PushScope,
            _: &str,
        ) -> Result<Option<PushMessageView>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn list_messages(
            &self,
            _: &PushScope,
            _: i64,
            _: i64,
            _: &MessageFilter,
        ) -> Result<PushPage<PushMessageView>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn create_message(
            &self,
            _: &PushScope,
            _: &NewMessageRecord,
            _: &[NewDeliveryRecord],
        ) -> Result<PushMessageView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn list_deliveries(
            &self,
            _: &PushScope,
            _: &str,
            _: i64,
            _: i64,
        ) -> Result<PushPage<PushDeliveryView>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn apply_delivery_result(
            &self,
            _: &PushScope,
            _: &crate::domain::DeliveryResultRecord,
        ) -> Result<(), PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn refresh_message_counters(
            &self,
            _: &PushScope,
            _: &str,
        ) -> Result<PushMessageView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn cancel_message(
            &self,
            _: &PushScope,
            _: &str,
        ) -> Result<PushMessageView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn record_receipt(
            &self,
            _: &PushScope,
            _: &NewReceiptRecord,
        ) -> Result<bool, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn claim_due_messages(
            &self,
            _: i64,
            _: &str,
        ) -> Result<Vec<crate::domain::ScheduledMessageRecord>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn enqueue_message_deliveries(
            &self,
            _: &PushScope,
            _: &str,
            _: &[NewDeliveryRecord],
        ) -> Result<PushMessageView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn fail_message(
            &self,
            _: &PushScope,
            _: &str,
            _: &str,
            _: &str,
        ) -> Result<PushMessageView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn claim_due_deliveries(
            &self,
            _: i64,
            _: &str,
        ) -> Result<Vec<crate::domain::DueDeliveryRecord>, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn purge_expired_messages(&self, _: i64) -> Result<u64, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn increment_usage(&self, _: &PushScope, _: &str, _: i64) -> Result<(), PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn get_usage(&self, _: &PushScope, _: &str) -> Result<PushUsageView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn usage_export(
            &self,
            _: &PushScope,
            _: &str,
        ) -> Result<crate::domain::PushUsageExportView, PushError> {
            Err(PushError::unavailable("unused"))
        }
        async fn dashboard(&self, _: &PushScope, _: i64) -> Result<PushDashboardView, PushError> {
            Err(PushError::unavailable("unused"))
        }
    }
}
