//! Persistence port for the cloud push bounded context.

use async_trait::async_trait;

use crate::domain::{
    ApplicationPatchRecord, CredentialAuthRecord, DeliveryResultRecord, EndpointDeliveryRecord,
    EndpointFilter, EndpointPatchRecord, EnvironmentPatchRecord, MessageFilter,
    NewApplicationRecord, NewCredentialRecord, NewDeliveryRecord, NewEndpointRecord,
    NewMessageRecord, NewProviderAccountRecord, NewReceiptRecord,
    NewTemplateRecord as TemplateRecord, ProviderAccountSecretRecord, PushAdminSubject,
    PushApplicationView, PushCredentialView, PushDashboardView, PushDeliveryView, PushEndpointView,
    PushEnvironmentView, PushMessageView, PushPage, PushProviderAccountView, PushScope,
    PushTargetSpec, PushTemplateView, PushUsageView, UpdateProviderAccountRecord,
    UpdateTemplateRecord,
};

/// Storage port implemented by the SQLx repository.
#[async_trait]
pub trait PushStore: Send + Sync {
    /// Ensures the target application and environment exist and are enabled.
    async fn ensure_scope_active(&self, scope: &PushScope) -> Result<(), crate::error::PushError>;

    /// Lists applications owned by the admin subject.
    async fn list_applications(
        &self,
        subject: &PushAdminSubject,
        page: i64,
        page_size: i64,
        query: Option<&str>,
    ) -> Result<PushPage<PushApplicationView>, crate::error::PushError>;

    /// Loads one application by scope (only tenant/org + application id are used).
    async fn get_application(
        &self,
        tenant_id: i64,
        organization_id: i64,
        application_id: &str,
    ) -> Result<PushApplicationView, crate::error::PushError>;

    /// Creates an application and its three environments.
    async fn create_application(
        &self,
        subject: &PushAdminSubject,
        record: &NewApplicationRecord,
    ) -> Result<PushApplicationView, crate::error::PushError>;

    /// Updates an application.
    async fn update_application(
        &self,
        subject: &PushAdminSubject,
        tenant_id: i64,
        organization_id: i64,
        application_id: &str,
        patch: &ApplicationPatchRecord,
    ) -> Result<PushApplicationView, crate::error::PushError>;

    /// Lists environments for an application.
    async fn list_environments(
        &self,
        tenant_id: i64,
        organization_id: i64,
        application_id: &str,
    ) -> Result<Vec<PushEnvironmentView>, crate::error::PushError>;

    /// Updates one environment's enabled flag and/or commercial limits.
    async fn update_environment(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        patch: &EnvironmentPatchRecord,
    ) -> Result<PushEnvironmentView, crate::error::PushError>;

    /// Lists credentials for one app/environment.
    async fn list_credentials(
        &self,
        scope: &PushScope,
    ) -> Result<Vec<PushCredentialView>, crate::error::PushError>;

    /// Creates a server credential.
    async fn create_credential(
        &self,
        scope: &PushScope,
        record: &NewCredentialRecord,
    ) -> Result<PushCredentialView, crate::error::PushError>;

    /// Revokes a credential; returns the updated row.
    async fn revoke_credential(
        &self,
        scope: &PushScope,
        credential_id: &str,
        actor_id: &str,
    ) -> Result<PushCredentialView, crate::error::PushError>;

    /// Finds an active credential by its non-secret lookup prefix.
    async fn find_active_credential_by_prefix(
        &self,
        prefix: &str,
    ) -> Result<Option<CredentialAuthRecord>, crate::error::PushError>;

    /// Updates `last_used_at` for a credential.
    async fn touch_credential(
        &self,
        scope: &PushScope,
        credential_id: &str,
    ) -> Result<(), crate::error::PushError>;

    /// Lists provider accounts for one scope.
    async fn list_provider_accounts(
        &self,
        scope: &PushScope,
        provider: Option<&str>,
    ) -> Result<Vec<PushProviderAccountView>, crate::error::PushError>;

    /// Loads one provider account including encrypted secret material.
    async fn get_provider_account_secret(
        &self,
        scope: &PushScope,
        provider_account_id: &str,
    ) -> Result<ProviderAccountSecretRecord, crate::error::PushError>;

    /// Creates a provider account.
    async fn create_provider_account(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        record: &NewProviderAccountRecord,
    ) -> Result<PushProviderAccountView, crate::error::PushError>;

    /// Updates a provider account.
    async fn update_provider_account(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        provider_account_id: &str,
        record: &UpdateProviderAccountRecord,
    ) -> Result<PushProviderAccountView, crate::error::PushError>;

    /// Deletes a provider account.
    async fn delete_provider_account(
        &self,
        subject: &PushAdminSubject,
        scope: &PushScope,
        provider_account_id: &str,
    ) -> Result<(), crate::error::PushError>;

    /// Finds the provider account used for a delivery.
    async fn find_provider_account_for_delivery(
        &self,
        scope: &PushScope,
        provider: &str,
    ) -> Result<Option<ProviderAccountSecretRecord>, crate::error::PushError>;

    /// Inserts or updates a device endpoint by `device_key`.
    async fn upsert_endpoint(
        &self,
        scope: &PushScope,
        record: &NewEndpointRecord,
    ) -> Result<PushEndpointView, crate::error::PushError>;

    /// Updates an existing endpoint.
    async fn update_endpoint(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
        patch: &EndpointPatchRecord,
    ) -> Result<PushEndpointView, crate::error::PushError>;

    /// Loads one endpoint.
    async fn get_endpoint(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
    ) -> Result<PushEndpointView, crate::error::PushError>;

    /// Lists endpoints with server-side pagination.
    async fn list_endpoints(
        &self,
        scope: &PushScope,
        page: i64,
        page_size: i64,
        filter: &EndpointFilter,
    ) -> Result<PushPage<PushEndpointView>, crate::error::PushError>;

    /// Marks an endpoint unregistered (soft removal preserving delivery history).
    async fn unregister_endpoint(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
        external_user_id: Option<&str>,
    ) -> Result<(), crate::error::PushError>;

    /// Marks an endpoint invalid after a provider token rejection.
    async fn invalidate_endpoint(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
    ) -> Result<(), crate::error::PushError>;

    /// Resolves active endpoints for a target specification.
    async fn resolve_endpoints(
        &self,
        scope: &PushScope,
        target: &PushTargetSpec,
        limit: i64,
    ) -> Result<Vec<EndpointDeliveryRecord>, crate::error::PushError>;

    /// Loads an endpoint with encrypted token for delivery.
    async fn get_endpoint_delivery(
        &self,
        scope: &PushScope,
        endpoint_id: &str,
    ) -> Result<EndpointDeliveryRecord, crate::error::PushError>;

    /// Lists templates.
    async fn list_templates(
        &self,
        scope: &PushScope,
        page: i64,
        page_size: i64,
        query: Option<&str>,
    ) -> Result<PushPage<PushTemplateView>, crate::error::PushError>;

    /// Loads a template by code.
    async fn get_template_by_code(
        &self,
        scope: &PushScope,
        template_code: &str,
    ) -> Result<PushTemplateView, crate::error::PushError>;

    /// Creates a template.
    async fn create_template(
        &self,
        scope: &PushScope,
        record: &TemplateRecord,
    ) -> Result<PushTemplateView, crate::error::PushError>;

    /// Updates a template.
    async fn update_template(
        &self,
        scope: &PushScope,
        template_id: &str,
        record: &UpdateTemplateRecord,
    ) -> Result<PushTemplateView, crate::error::PushError>;

    /// Deletes a template.
    async fn delete_template(
        &self,
        scope: &PushScope,
        template_id: &str,
    ) -> Result<(), crate::error::PushError>;

    /// Loads a message.
    async fn get_message(
        &self,
        scope: &PushScope,
        message_id: &str,
    ) -> Result<PushMessageView, crate::error::PushError>;

    /// Finds a message by idempotency key inside the scope.
    async fn get_message_by_idempotency(
        &self,
        scope: &PushScope,
        idempotency_key: &str,
    ) -> Result<Option<PushMessageView>, crate::error::PushError>;

    /// Lists messages with server-side pagination.
    async fn list_messages(
        &self,
        scope: &PushScope,
        page: i64,
        page_size: i64,
        filter: &MessageFilter,
    ) -> Result<PushPage<PushMessageView>, crate::error::PushError>;

    /// Creates a message and its queued deliveries atomically.
    async fn create_message(
        &self,
        scope: &PushScope,
        record: &NewMessageRecord,
        deliveries: &[NewDeliveryRecord],
    ) -> Result<PushMessageView, crate::error::PushError>;

    /// Lists deliveries for one message.
    async fn list_deliveries(
        &self,
        scope: &PushScope,
        message_id: &str,
        page: i64,
        page_size: i64,
    ) -> Result<PushPage<PushDeliveryView>, crate::error::PushError>;

    /// Updates one delivery result.
    async fn apply_delivery_result(
        &self,
        scope: &PushScope,
        result: &DeliveryResultRecord,
    ) -> Result<(), crate::error::PushError>;

    /// Recomputes message counters and aggregate status from deliveries.
    async fn refresh_message_counters(
        &self,
        scope: &PushScope,
        message_id: &str,
    ) -> Result<PushMessageView, crate::error::PushError>;

    /// Cancels a message that has not completed.
    async fn cancel_message(
        &self,
        scope: &PushScope,
        message_id: &str,
    ) -> Result<PushMessageView, crate::error::PushError>;

    /// Stores a receipt and advances the matching delivery state. Returns
    /// `true` when this `(delivery, event_type)` receipt is new, or `false`
    /// when it was a duplicate replay and no counters should change.
    async fn record_receipt(
        &self,
        scope: &PushScope,
        record: &NewReceiptRecord,
    ) -> Result<bool, crate::error::PushError>;

    /// Claims due scheduled messages with a worker lease.
    async fn claim_due_messages(
        &self,
        limit: i64,
        lock_owner: &str,
    ) -> Result<Vec<crate::domain::ScheduledMessageRecord>, crate::error::PushError>;

    /// Atomically enqueues deliveries for a claimed scheduled message and moves
    /// the message out of `sending`.
    async fn enqueue_message_deliveries(
        &self,
        scope: &PushScope,
        message_id: &str,
        deliveries: &[NewDeliveryRecord],
    ) -> Result<PushMessageView, crate::error::PushError>;

    /// Marks a claimed message as failed when it cannot be prepared for
    /// delivery (invalid stored target, no active endpoints, etc.).
    async fn fail_message(
        &self,
        scope: &PushScope,
        message_id: &str,
        failure_code: &str,
        failure_message: &str,
    ) -> Result<PushMessageView, crate::error::PushError>;

    /// Claims due queued deliveries with a worker lease.
    async fn claim_due_deliveries(
        &self,
        limit: i64,
        lock_owner: &str,
    ) -> Result<Vec<crate::domain::DueDeliveryRecord>, crate::error::PushError>;

    /// Deletes terminal messages past their environment's retention window
    /// (cascading deliveries and receipts) and returns the deleted count.
    async fn purge_expired_messages(&self, limit: i64) -> Result<u64, crate::error::PushError>;

    /// Increments a usage metric for the current period.
    async fn increment_usage(
        &self,
        scope: &PushScope,
        metric: &str,
        delta: i64,
    ) -> Result<(), crate::error::PushError>;

    /// Reads usage for one billing period.
    async fn get_usage(
        &self,
        scope: &PushScope,
        period: &str,
    ) -> Result<PushUsageView, crate::error::PushError>;

    /// Builds a monthly usage export with per-day activity for billing.
    async fn usage_export(
        &self,
        scope: &PushScope,
        period: &str,
    ) -> Result<crate::domain::PushUsageExportView, crate::error::PushError>;

    /// Computes the dashboard for the last `days` days.
    async fn dashboard(
        &self,
        scope: &PushScope,
        days: i64,
    ) -> Result<PushDashboardView, crate::error::PushError>;
}
