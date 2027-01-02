use sdkwork_web_core::{HttpMethod, HttpRoute, HttpRouteManifest};

use crate::paths::SDK_DOMAIN;

const fn push_read(
    method: HttpMethod,
    path: &'static str,
    operation_id: &'static str,
) -> HttpRoute {
    HttpRoute::dual_token(method, path, SDK_DOMAIN, operation_id)
        .with_required_permission("messaging.pushMessages.get")
}

const fn push_write(
    method: HttpMethod,
    path: &'static str,
    operation_id: &'static str,
) -> HttpRoute {
    HttpRoute::dual_token(method, path, SDK_DOMAIN, operation_id)
        .with_required_permission("messaging.pushMessages.post")
}

const HTTP_ROUTES: &[HttpRoute] = &[
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/notifications",
        SDK_DOMAIN,
        "messaging.notifications.list",
    )
    .with_required_permission("messaging.notifications.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/notifications",
        SDK_DOMAIN,
        "messaging.notifications.create",
    )
    .with_required_permission("messaging.notifications.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/announcements",
        SDK_DOMAIN,
        "messaging.announcements.list",
    )
    .with_required_permission("messaging.announcements.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/announcements",
        SDK_DOMAIN,
        "messaging.announcements.publish",
    )
    .with_required_permission("messaging.announcements.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/push_messages",
        SDK_DOMAIN,
        "messaging.pushMessages.list",
    )
    .with_required_permission("messaging.pushMessages.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/push_messages",
        SDK_DOMAIN,
        "messaging.pushMessages.send",
    )
    .with_required_permission("messaging.pushMessages.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/outbound_messages",
        SDK_DOMAIN,
        "messaging.outboundMessages.list",
    )
    .with_required_permission("messaging.outboundMessages.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/outbound_messages",
        SDK_DOMAIN,
        "messaging.outboundMessages.send",
    )
    .with_required_permission("messaging.outboundMessages.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/email/send_records",
        SDK_DOMAIN,
        "messaging.emailSendRecords.list",
    )
    .with_required_permission("messaging.outboundMessages.get"),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/email/send_records/{recordId}",
        SDK_DOMAIN,
        "messaging.emailSendRecords.retrieve",
    )
    .with_required_permission("messaging.outboundMessages.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/email/send_records/{recordId}/resend",
        SDK_DOMAIN,
        "messaging.emailSendRecords.redispatch",
    )
    .with_required_permission("messaging.outboundMessages.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/sms/send_records",
        SDK_DOMAIN,
        "messaging.smsSendRecords.list",
    )
    .with_required_permission("messaging.outboundMessages.get"),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/sms/send_records/{recordId}",
        SDK_DOMAIN,
        "messaging.smsSendRecords.retrieve",
    )
    .with_required_permission("messaging.outboundMessages.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/sms/send_records/{recordId}/resend",
        SDK_DOMAIN,
        "messaging.smsSendRecords.redispatch",
    )
    .with_required_permission("messaging.outboundMessages.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/dashboard",
        SDK_DOMAIN,
        "messaging.dashboard.retrieve",
    )
    .with_required_permission("messaging.notifications.get"),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/verification_policies",
        SDK_DOMAIN,
        "messaging.verificationPolicies.list",
    )
    .with_required_permission("messaging.verificationPolicies.get"),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/backend/v3/api/messaging/verification_policies/{policyId}",
        SDK_DOMAIN,
        "messaging.verificationPolicies.update",
    )
    .with_required_permission("messaging.verificationPolicies.put")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/email/accounts",
        SDK_DOMAIN,
        "messaging.emailAccounts.list",
    )
    .with_required_permission("messaging.emailAccounts.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/email/accounts",
        SDK_DOMAIN,
        "messaging.emailAccounts.create",
    )
    .with_required_permission("messaging.emailAccounts.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/email/accounts/{accountId}",
        SDK_DOMAIN,
        "messaging.emailAccounts.retrieve",
    )
    .with_required_permission("messaging.emailAccounts.get"),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/backend/v3/api/messaging/email/accounts/{accountId}",
        SDK_DOMAIN,
        "messaging.emailAccounts.update",
    )
    .with_required_permission("messaging.emailAccounts.put")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Delete,
        "/backend/v3/api/messaging/email/accounts/{accountId}",
        SDK_DOMAIN,
        "messaging.emailAccounts.delete",
    )
    .with_required_permission("messaging.emailAccounts.delete")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/email/providers/{provider}/initialize",
        SDK_DOMAIN,
        "messaging.emailProviders.initialize",
    )
    .with_required_permission("messaging.emailAccounts.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/email/senders",
        SDK_DOMAIN,
        "messaging.emailSenders.list",
    )
    .with_required_permission("messaging.emailSenders.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/email/senders",
        SDK_DOMAIN,
        "messaging.emailSenders.create",
    )
    .with_required_permission("messaging.emailSenders.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/email/senders/{senderId}",
        SDK_DOMAIN,
        "messaging.emailSenders.retrieve",
    )
    .with_required_permission("messaging.channels.get"),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/backend/v3/api/messaging/email/senders/{senderId}",
        SDK_DOMAIN,
        "messaging.emailSenders.update",
    )
    .with_required_permission("messaging.emailSenders.put")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Delete,
        "/backend/v3/api/messaging/email/senders/{senderId}",
        SDK_DOMAIN,
        "messaging.emailSenders.delete",
    )
    .with_required_permission("messaging.emailSenders.delete")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/email/send_rules",
        SDK_DOMAIN,
        "messaging.emailSendRules.list",
    )
    .with_required_permission("messaging.emailSendRules.get"),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/backend/v3/api/messaging/email/send_rules/{scenario}",
        SDK_DOMAIN,
        "messaging.emailSendRules.update",
    )
    .with_required_permission("messaging.emailSendRules.put")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/sms/accounts",
        SDK_DOMAIN,
        "messaging.smsAccounts.list",
    )
    .with_required_permission("messaging.smsAccounts.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/sms/accounts",
        SDK_DOMAIN,
        "messaging.smsAccounts.create",
    )
    .with_required_permission("messaging.smsAccounts.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/sms/accounts/{accountId}",
        SDK_DOMAIN,
        "messaging.smsAccounts.retrieve",
    )
    .with_required_permission("messaging.smsAccounts.get"),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/backend/v3/api/messaging/sms/accounts/{accountId}",
        SDK_DOMAIN,
        "messaging.smsAccounts.update",
    )
    .with_required_permission("messaging.smsAccounts.put")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Delete,
        "/backend/v3/api/messaging/sms/accounts/{accountId}",
        SDK_DOMAIN,
        "messaging.smsAccounts.delete",
    )
    .with_required_permission("messaging.smsAccounts.delete")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/sms/providers/{provider}/initialize",
        SDK_DOMAIN,
        "messaging.smsProviders.initialize",
    )
    .with_required_permission("messaging.smsAccounts.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/sms/signatures",
        SDK_DOMAIN,
        "messaging.smsSignatures.list",
    )
    .with_required_permission("messaging.smsSignatures.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/sms/signatures",
        SDK_DOMAIN,
        "messaging.smsSignatures.create",
    )
    .with_required_permission("messaging.smsSignatures.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/sms/signatures/{signatureId}",
        SDK_DOMAIN,
        "messaging.smsSignatures.retrieve",
    )
    .with_required_permission("messaging.smsSignatures.get"),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/backend/v3/api/messaging/sms/signatures/{signatureId}",
        SDK_DOMAIN,
        "messaging.smsSignatures.update",
    )
    .with_required_permission("messaging.smsSignatures.put")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Delete,
        "/backend/v3/api/messaging/sms/signatures/{signatureId}",
        SDK_DOMAIN,
        "messaging.smsSignatures.delete",
    )
    .with_required_permission("messaging.smsSignatures.delete")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/sms/send_rules",
        SDK_DOMAIN,
        "messaging.smsSendRules.list",
    )
    .with_required_permission("messaging.smsSendRules.get"),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/backend/v3/api/messaging/sms/send_rules/{scenario}",
        SDK_DOMAIN,
        "messaging.smsSendRules.update",
    )
    .with_required_permission("messaging.smsSendRules.put")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/templates",
        SDK_DOMAIN,
        "messaging.templates.list",
    )
    .with_required_permission("messaging.templates.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/templates",
        SDK_DOMAIN,
        "messaging.templates.create",
    )
    .with_required_permission("messaging.templates.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/templates/{templateId}",
        SDK_DOMAIN,
        "messaging.templates.retrieve",
    )
    .with_required_permission("messaging.templates.get"),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/backend/v3/api/messaging/templates/{templateId}",
        SDK_DOMAIN,
        "messaging.templates.update",
    )
    .with_required_permission("messaging.templates.put")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Delete,
        "/backend/v3/api/messaging/templates/{templateId}",
        SDK_DOMAIN,
        "messaging.templates.delete",
    )
    .with_required_permission("messaging.templates.delete")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/messaging/templates/{templateId}/providers",
        SDK_DOMAIN,
        "messaging.templateProviders.list",
    )
    .with_required_permission("messaging.templates.get"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/templates/{templateId}/providers/sync",
        SDK_DOMAIN,
        "messaging.templateProviders.sync",
    )
    .with_required_permission("messaging.templates.put")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/backend/v3/api/messaging/templates/{templateId}/providers/{provider}",
        SDK_DOMAIN,
        "messaging.templateProviders.update",
    )
    .with_required_permission("messaging.templates.put")
    .with_idempotent(true),
    // Cloud push console operations. All use the existing pushMessages
    // read/write permission pair so IAM role grants need no migration.
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/providers", "pushCloud.providers.list"),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications", "pushCloud.applications.list"),
    push_write(HttpMethod::Post, "/backend/v3/api/messaging/push/applications", "pushCloud.applications.create"),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications/{applicationId}", "pushCloud.applications.retrieve"),
    push_write(HttpMethod::Patch, "/backend/v3/api/messaging/push/applications/{applicationId}", "pushCloud.applications.update"),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications/{applicationId}/environments", "pushCloud.environments.list"),
    push_write(HttpMethod::Patch, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}", "pushCloud.environments.update"),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials", "pushCloud.credentials.list"),
    push_write(HttpMethod::Post, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials", "pushCloud.credentials.create"),
    push_write(HttpMethod::Post, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/revoke", "pushCloud.credentials.revoke"),
    push_write(HttpMethod::Post, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/rotate", "pushCloud.credentials.rotate"),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/providers", "pushCloud.providers.accounts.list"),
    push_write(HttpMethod::Post, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/providers", "pushCloud.providers.accounts.create"),
    push_write(HttpMethod::Put, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/providers/{providerAccountId}", "pushCloud.providers.accounts.update"),
    push_write(HttpMethod::Delete, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/providers/{providerAccountId}", "pushCloud.providers.accounts.delete"),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages", "pushCloud.messages.list"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages",
        SDK_DOMAIN,
        "pushCloud.messages.send",
    )
    .with_required_permission("messaging.pushMessages.post")
    .with_idempotent(true),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages/{messageId}", "pushCloud.messages.retrieve"),
    push_write(HttpMethod::Post, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages/{messageId}/cancel", "pushCloud.messages.cancel"),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages/{messageId}/deliveries", "pushCloud.messages.deliveries.list"),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/templates", "pushCloud.templates.list"),
    push_write(HttpMethod::Post, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/templates", "pushCloud.templates.create"),
    push_write(HttpMethod::Put, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/templates/{templateId}", "pushCloud.templates.update"),
    push_write(HttpMethod::Delete, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/templates/{templateId}", "pushCloud.templates.delete"),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/devices", "pushCloud.devices.list"),
    push_write(HttpMethod::Delete, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/devices/{deviceId}", "pushCloud.devices.delete"),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/stats", "pushCloud.stats.retrieve"),
    push_read(HttpMethod::Get, "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/usage", "pushCloud.usage.retrieve"),
];

pub fn backend_route_manifest() -> HttpRouteManifest {
    HttpRouteManifest::new(HTTP_ROUTES)
}

pub fn route_definitions() -> &'static [HttpRoute] {
    HTTP_ROUTES
}
