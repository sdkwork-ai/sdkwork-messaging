import { mkdir, readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import path from "node:path";
import { bootstrapOpenApiEnvelope } from "../../sdkwork-specs/tools/lib/migrate-openapi-legacy-envelope.mjs";
import { alignOpenApiOperationPatterns } from "../../sdkwork-specs/tools/lib/align-api-operation-patterns.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const GENERATOR_PATH = path.resolve(ROOT, "../sdkwork-sdk-generator/bin/sdkgen.js");
const VERSION = "1.5.0";
const OWNER = "sdkwork-messaging";

const FAMILIES = [
  {
    family: "sdkwork-messaging-app-sdk",
    title: "SDKWork Messaging App API",
    description: "App/client contract for in-app notifications, announcements, app push device registration, and verification codes.",
    apiAuthority: "sdkwork-messaging-app-api",
    surface: "app-api",
    sdkType: "app",
    prefix: "/app/v3/api",
    domain: "messaging",
    tag: "messaging",
    packageName: "@sdkwork/messaging-app-sdk",
    routeCrate: "sdkwork-routes-messaging-app-api",
    auth: "dual-token",
    routes: [
      route("GET", "/app/v3/api/messaging/notifications", "messaging.notifications.list", "messaging.notifications", "messaging.notifications.list", null, "MessagingNotificationListResponse", false),
      route("POST", "/app/v3/api/messaging/notifications/{notificationId}/read", "messaging.notifications.markRead", "messaging.notifications", "messaging.notifications.mark_read", null, "MessagingNotificationReceiptResponse", true, [pathParameter("notificationId")]),
      route("GET", "/app/v3/api/messaging/announcements", "messaging.announcements.list", "messaging.announcements", "messaging.announcements.list", null, "MessagingAnnouncementListResponse", false),
      route("POST", "/app/v3/api/messaging/announcements/{announcementId}/acknowledge", "messaging.announcements.acknowledge", "messaging.announcements", "messaging.announcements.acknowledge", null, "MessagingAnnouncementReceiptResponse", true, [pathParameter("announcementId")]),
      route("POST", "/app/v3/api/messaging/push_devices", "messaging.pushDevices.register", "messaging.pushDevices", "messaging.push_devices.register", "MessagingPushDeviceRegisterRequest", "MessagingPushDeviceResponse", true),
      route("DELETE", "/app/v3/api/messaging/push_devices/{deviceId}", "messaging.pushDevices.unregister", "messaging.pushDevices", "messaging.push_devices.unregister", null, "MessagingPushDeviceUnregisterResponse", true, [pathParameter("deviceId")]),
      // Pre-session verification-code commands: IAM login, registration, and
      // password-reset flows call these before any user session exists. They
      // carry only the bootstrap Access-Token, never a dual-token session.
      route("POST", "/app/v3/api/messaging/verification_codes", "messaging.verificationCodes.create", "messaging.verificationCodes", "messaging.verification_codes.create", "MessagingVerificationCodeCreateRequest", "MessagingVerificationCodeResponse", true, [], null, false, "credential-entry-bootstrap"),
      route("POST", "/app/v3/api/messaging/verification_codes/verify", "messaging.verificationCodes.verify", "messaging.verificationCodes", "messaging.verification_codes.verify", "MessagingVerificationCodeVerifyRequest", "MessagingVerificationCodeVerifyResponse", true, [], null, false, "credential-entry-bootstrap"),
    ],
  },
  {
    family: "sdkwork-messaging-backend-sdk",
    title: "SDKWork Messaging Backend API",
    description: "Backend/admin contract for notification creation, announcement publishing, app push delivery, SMS/email sends, verification policies, channel configuration, and message templates.",
    apiAuthority: "sdkwork-messaging-backend-api",
    surface: "backend-api",
    sdkType: "backend",
    prefix: "/backend/v3/api",
    domain: "messaging",
    tag: "messaging",
    packageName: "@sdkwork/messaging-backend-sdk",
    routeCrate: "sdkwork-routes-messaging-backend-api",
    auth: "dual-token",
    routes: [
      route("GET", "/backend/v3/api/messaging/notifications", "messaging.notifications.list", "messaging.notifications", "messaging.notifications.list", null, "MessagingNotificationListResponse", false),
      route("POST", "/backend/v3/api/messaging/notifications", "messaging.notifications.create", "messaging.notifications", "messaging.notifications.create", "MessagingNotificationCreateRequest", "MessagingNotificationResponse", true),
      route("GET", "/backend/v3/api/messaging/announcements", "messaging.announcements.list", "messaging.announcements", "messaging.announcements.list", null, "MessagingAnnouncementListResponse", false),
      route("POST", "/backend/v3/api/messaging/announcements", "messaging.announcements.publish", "messaging.announcements", "messaging.announcements.publish", "MessagingAnnouncementPublishRequest", "MessagingAnnouncementResponse", true),
      route("GET", "/backend/v3/api/messaging/push_messages", "messaging.pushMessages.list", "messaging.pushMessages", "messaging.push_messages.list", null, "MessagingPushMessageListResponse", false),
      route("POST", "/backend/v3/api/messaging/push_messages", "messaging.pushMessages.send", "messaging.pushMessages", "messaging.push_messages.send", "MessagingPushMessageSendRequest", "MessagingPushMessageResponse", true),
      route("GET", "/backend/v3/api/messaging/outbound_messages", "messaging.outboundMessages.list", "messaging.outboundMessages", "messaging.outbound_messages.list", null, "MessagingOutboundMessageListResponse", false),
      route("POST", "/backend/v3/api/messaging/outbound_messages", "messaging.outboundMessages.send", "messaging.outboundMessages", "messaging.outbound_messages.send", "MessagingOutboundMessageSendRequest", "MessagingOutboundMessageResponse", true),
      route("GET", "/backend/v3/api/messaging/email/send_records", "messaging.emailSendRecords.list", "messaging.emailSendRecords", "messaging.email_send_records.list", null, "MessagingSendRecordListResponse", false, [
        queryParameter("status", { type: "string", enum: ["accepted", "queued", "sent", "delivered", "failed", "opened", "cancelled", "expired"] }),
        queryParameter("q", { type: "string", maxLength: 128 }),
        queryParameter("from", { type: "string", maxLength: 40 }),
        queryParameter("to", { type: "string", maxLength: 40 }),
      ], "messaging.outboundMessages.get"),
      route("GET", "/backend/v3/api/messaging/email/send_records/{recordId}", "messaging.emailSendRecords.retrieve", "messaging.emailSendRecords", "messaging.email_send_records.retrieve", null, "MessagingSendRecord", false, [pathParameter("recordId")], "messaging.outboundMessages.get", false),
      route("POST", "/backend/v3/api/messaging/email/send_records/{recordId}/resend", "messaging.emailSendRecords.redispatch", "messaging.emailSendRecords", "messaging.email_send_records.redispatch", null, "MessagingOutboundMessageResponse", true, [pathParameter("recordId")], "messaging.outboundMessages.post"),
      route("GET", "/backend/v3/api/messaging/sms/send_records", "messaging.smsSendRecords.list", "messaging.smsSendRecords", "messaging.sms_send_records.list", null, "MessagingSendRecordListResponse", false, [
        queryParameter("status", { type: "string", enum: ["accepted", "queued", "sent", "delivered", "failed", "opened", "cancelled", "expired"] }),
        queryParameter("q", { type: "string", maxLength: 128 }),
        queryParameter("from", { type: "string", maxLength: 40 }),
        queryParameter("to", { type: "string", maxLength: 40 }),
      ], "messaging.outboundMessages.get"),
      route("GET", "/backend/v3/api/messaging/sms/send_records/{recordId}", "messaging.smsSendRecords.retrieve", "messaging.smsSendRecords", "messaging.sms_send_records.retrieve", null, "MessagingSendRecord", false, [pathParameter("recordId")], "messaging.outboundMessages.get", false),
      route("POST", "/backend/v3/api/messaging/sms/send_records/{recordId}/resend", "messaging.smsSendRecords.redispatch", "messaging.smsSendRecords", "messaging.sms_send_records.redispatch", null, "MessagingOutboundMessageResponse", true, [pathParameter("recordId")], "messaging.outboundMessages.post"),
      route("GET", "/backend/v3/api/messaging/dashboard", "messaging.dashboard.retrieve", "messaging.dashboard", "messaging.dashboard.retrieve", null, "MessagingDashboardSummary", false, [
        queryParameter("range", { type: "integer", minimum: 1, maximum: 365, default: 30 }),
      ], "messaging.notifications.get", false),
      route("GET", "/backend/v3/api/messaging/verification_policies", "messaging.verificationPolicies.list", "messaging.verificationPolicies", "messaging.verification_policies.list", null, "MessagingVerificationPolicyListResponse", false),
      route("PUT", "/backend/v3/api/messaging/verification_policies/{policyId}", "messaging.verificationPolicies.update", "messaging.verificationPolicies", "messaging.verification_policies.update", "MessagingVerificationPolicyUpdateRequest", "MessagingVerificationPolicyResponse", true, [pathParameter("policyId")]),
      route("GET", "/backend/v3/api/messaging/email/accounts", "messaging.emailAccounts.list", "messaging.emailAccounts", "messaging.emailAccounts.list", null, "MessagingEmailAccountListResponse", false),
      route("POST", "/backend/v3/api/messaging/email/accounts", "messaging.emailAccounts.create", "messaging.emailAccounts", "messaging.emailAccounts.create", "MessagingEmailAccountCreateRequest", "MessagingEmailAccountResponse", true),
      route("GET", "/backend/v3/api/messaging/email/accounts/{accountId}", "messaging.emailAccounts.retrieve", "messaging.emailAccounts", "messaging.emailAccounts.retrieve", null, "MessagingEmailAccountResponse", false, [accountIdParameter()]),
      route("PUT", "/backend/v3/api/messaging/email/accounts/{accountId}", "messaging.emailAccounts.update", "messaging.emailAccounts", "messaging.emailAccounts.update", "MessagingEmailAccountUpdateRequest", "MessagingEmailAccountResponse", true, [accountIdParameter()]),
      route("DELETE", "/backend/v3/api/messaging/email/accounts/{accountId}", "messaging.emailAccounts.delete", "messaging.emailAccounts", "messaging.emailAccounts.delete", null, null, true, [accountIdParameter()]),
      // One-click provider initialization: idempotently converges the account,
      // sender identity, and scenario routing steps for one provider. The
      // permission is the existing account-write permission (the command
      // mutates account configuration), so operators keep their current grant.
      route("POST", "/backend/v3/api/messaging/email/providers/{provider}/initialize", "messaging.emailProviders.initialize", "messaging.emailProviders", "messaging.emailProviders.initialize", null, "MessagingProviderInitializeResponse", true, [providerParameter()], "messaging.emailAccounts.post"),
      route("GET", "/backend/v3/api/messaging/email/senders", "messaging.emailSenders.list", "messaging.emailSenders", "messaging.emailSenders.list", null, "MessagingEmailSenderListResponse", false, [accountIdQueryParameter()]),
      route("POST", "/backend/v3/api/messaging/email/senders", "messaging.emailSenders.create", "messaging.emailSenders", "messaging.emailSenders.create", "MessagingEmailSenderCreateRequest", "MessagingEmailSenderResponse", true),
      route("GET", "/backend/v3/api/messaging/email/senders/{senderId}", "messaging.emailSenders.retrieve", "messaging.emailSenders", "messaging.emailSenders.retrieve", null, "MessagingEmailSenderResponse", false, [senderIdParameter()]),
      route("PUT", "/backend/v3/api/messaging/email/senders/{senderId}", "messaging.emailSenders.update", "messaging.emailSenders", "messaging.emailSenders.update", "MessagingEmailSenderUpdateRequest", "MessagingEmailSenderResponse", true, [senderIdParameter()]),
      route("DELETE", "/backend/v3/api/messaging/email/senders/{senderId}", "messaging.emailSenders.delete", "messaging.emailSenders", "messaging.emailSenders.delete", null, null, true, [senderIdParameter()]),
      // Bounded collection: exactly four scenario rows exist per scope (schema-enforced
      // by uk_messaging_email_send_rule_scope_scenario); pagination omitted per PAGINATION_SPEC §11.
      route("GET", "/backend/v3/api/messaging/email/send_rules", "messaging.emailSendRules.list", "messaging.emailSendRules", "messaging.emailSendRules.list", null, "MessagingEmailSendRuleListResponse", false),
      route("PUT", "/backend/v3/api/messaging/email/send_rules/{scenario}", "messaging.emailSendRules.update", "messaging.emailSendRules", "messaging.emailSendRules.update", "MessagingEmailSendRuleUpdateRequest", "MessagingEmailSendRuleResponse", true, [scenarioParameter()]),
      route("GET", "/backend/v3/api/messaging/sms/accounts", "messaging.smsAccounts.list", "messaging.smsAccounts", "messaging.smsAccounts.list", null, "MessagingSmsAccountListResponse", false),
      route("POST", "/backend/v3/api/messaging/sms/accounts", "messaging.smsAccounts.create", "messaging.smsAccounts", "messaging.smsAccounts.create", "MessagingSmsAccountCreateRequest", "MessagingSmsAccountResponse", true),
      route("GET", "/backend/v3/api/messaging/sms/accounts/{accountId}", "messaging.smsAccounts.retrieve", "messaging.smsAccounts", "messaging.smsAccounts.retrieve", null, "MessagingSmsAccountResponse", false, [accountIdParameter()]),
      route("PUT", "/backend/v3/api/messaging/sms/accounts/{accountId}", "messaging.smsAccounts.update", "messaging.smsAccounts", "messaging.smsAccounts.update", "MessagingSmsAccountUpdateRequest", "MessagingSmsAccountResponse", true, [accountIdParameter()]),
      route("DELETE", "/backend/v3/api/messaging/sms/accounts/{accountId}", "messaging.smsAccounts.delete", "messaging.smsAccounts", "messaging.smsAccounts.delete", null, null, true, [accountIdParameter()]),
      // One-click provider initialization: idempotently converges the account,
      // signature identity, and scenario routing steps for one provider.
      route("POST", "/backend/v3/api/messaging/sms/providers/{provider}/initialize", "messaging.smsProviders.initialize", "messaging.smsProviders", "messaging.smsProviders.initialize", null, "MessagingProviderInitializeResponse", true, [providerParameter()], "messaging.smsAccounts.post"),
      route("GET", "/backend/v3/api/messaging/sms/signatures", "messaging.smsSignatures.list", "messaging.smsSignatures", "messaging.smsSignatures.list", null, "MessagingSmsSignatureListResponse", false, [accountIdQueryParameter()]),
      route("POST", "/backend/v3/api/messaging/sms/signatures", "messaging.smsSignatures.create", "messaging.smsSignatures", "messaging.smsSignatures.create", "MessagingSmsSignatureCreateRequest", "MessagingSmsSignatureResponse", true),
      route("GET", "/backend/v3/api/messaging/sms/signatures/{signatureId}", "messaging.smsSignatures.retrieve", "messaging.smsSignatures", "messaging.smsSignatures.retrieve", null, "MessagingSmsSignatureResponse", false, [signatureIdParameter()]),
      route("PUT", "/backend/v3/api/messaging/sms/signatures/{signatureId}", "messaging.smsSignatures.update", "messaging.smsSignatures", "messaging.smsSignatures.update", "MessagingSmsSignatureUpdateRequest", "MessagingSmsSignatureResponse", true, [signatureIdParameter()]),
      route("DELETE", "/backend/v3/api/messaging/sms/signatures/{signatureId}", "messaging.smsSignatures.delete", "messaging.smsSignatures", "messaging.smsSignatures.delete", null, null, true, [signatureIdParameter()]),
      // Bounded collection: exactly four scenario rows exist per scope (schema-enforced
      // by uk_messaging_sms_send_rule_scope_scenario); pagination omitted per PAGINATION_SPEC §11.
      route("GET", "/backend/v3/api/messaging/sms/send_rules", "messaging.smsSendRules.list", "messaging.smsSendRules", "messaging.smsSendRules.list", null, "MessagingSmsSendRuleListResponse", false),
      route("PUT", "/backend/v3/api/messaging/sms/send_rules/{scenario}", "messaging.smsSendRules.update", "messaging.smsSendRules", "messaging.smsSendRules.update", "MessagingSmsSendRuleUpdateRequest", "MessagingSmsSendRuleResponse", true, [scenarioParameter()]),
      route("GET", "/backend/v3/api/messaging/templates", "messaging.templates.list", "messaging.templates", "messaging.templates.list", null, "MessagingTemplateListResponse", false, [
        queryParameter("channel", { type: "string", enum: ["sms", "email"] }),
        queryParameter("status", { type: "string", enum: ["draft", "active", "disabled"] }),
        queryParameter("q", { type: "string", maxLength: 128 }),
      ]),
      route("POST", "/backend/v3/api/messaging/templates", "messaging.templates.create", "messaging.templates", "messaging.templates.create", "MessagingTemplateCreateRequest", "MessagingTemplateResponse", true),
      route("GET", "/backend/v3/api/messaging/templates/{templateId}", "messaging.templates.retrieve", "messaging.templates", "messaging.templates.retrieve", null, "MessagingTemplateResponse", false, [pathParameter("templateId")]),
      route("PUT", "/backend/v3/api/messaging/templates/{templateId}", "messaging.templates.update", "messaging.templates", "messaging.templates.update", "MessagingTemplateUpdateRequest", "MessagingTemplateResponse", true, [pathParameter("templateId")]),
      route("DELETE", "/backend/v3/api/messaging/templates/{templateId}", "messaging.templates.delete", "messaging.templates", "messaging.templates.delete", null, null, true, [pathParameter("templateId")]),
      route("GET", "/backend/v3/api/messaging/templates/{templateId}/providers", "messaging.templateProviders.list", "messaging.templateProviders", "messaging.templateProviders.list", null, "MessagingTemplateProviderListResponse", false, [pathParameter("templateId")], "messaging.templates.get", false),
      route("POST", "/backend/v3/api/messaging/templates/{templateId}/providers/sync", "messaging.templateProviders.sync", "messaging.templateProviders", "messaging.templateProviders.sync", "MessagingTemplateProviderSyncRequest", "MessagingTemplateProviderSyncResponse", true, [pathParameter("templateId")]),
      route("PUT", "/backend/v3/api/messaging/templates/{templateId}/providers/{provider}", "messaging.templateProviders.update", "messaging.templateProviders", "messaging.templateProviders.update", "MessagingTemplateProviderUpdateRequest", "MessagingTemplateProviderResponse", true, [pathParameter("templateId"), providerParameter()]),
    ],
  },
];

async function ensureDir(filePath) {
  await mkdir(path.dirname(filePath), { recursive: true });
}

async function writeJson(filePath, value) {
  await ensureDir(filePath);
  await writeFile(filePath, `${JSON.stringify(value, null, 2)}\n`, "utf8");
}

async function writeText(filePath, value) {
  await ensureDir(filePath);
  await writeFile(filePath, value, "utf8");
}

function route(method, routePath, operationId, resource, auditEvent, requestSchema, responseSchema, idempotent, parameters = [], permission = null, pageable = true, auth = null) {
  return {
    method,
    path: routePath,
    operationId,
    resource,
    auditEvent,
    requestSchema,
    responseSchema,
    idempotent,
    parameters,
    permission,
    pageable,
    auth,
  };
}

function pathParameter(name) {
  return {
    name,
    in: "path",
    required: true,
    schema: { type: "string", minLength: 1 },
  };
}

function accountIdParameter() {
  return pathParameter("accountId");
}

function providerParameter() {
  return pathParameter("provider");
}

function signatureIdParameter() {
  return pathParameter("signatureId");
}

function senderIdParameter() {
  return pathParameter("senderId");
}

function scenarioParameter() {
  return {
    name: "scenario",
    in: "path",
    required: true,
    schema: {
      type: "string",
      enum: ["default", "verification_code", "system_notification", "marketing"],
    },
  };
}

function accountIdQueryParameter() {
  return queryParameter("account_id", { type: "string", pattern: "^[0-9]+$" });
}

function queryParameter(name, schema) {
  return {
    name,
    in: "query",
    required: false,
    schema,
  };
}

function idempotencyHeaderParameter() {
  return {
    name: "Idempotency-Key",
    in: "header",
    required: true,
    description: "Client-provided retry key for this command. It is scoped by tenant, principal, method, and path.",
    schema: {
      type: "string",
      minLength: 8,
      maxLength: 256,
    },
    "x-sdkwork-idempotency-key": true,
  };
}

function pageParameters() {
  return [
    {
      name: "page",
      in: "query",
      required: false,
      schema: { type: "integer", minimum: 1, default: 1 },
    },
    {
      name: "page_size",
      in: "query",
      required: false,
      schema: { type: "integer", minimum: 1, maximum: 200, default: 20 },
    },
  ];
}

function problemResponses() {
  const response = (description) => ({
    description,
    content: {
      "application/problem+json": {
        schema: { $ref: "#/components/schemas/ProblemDetail" },
      },
    },
  });
  return {
    400: response("Bad request"),
    401: response("Unauthorized"),
    403: response("Forbidden"),
    404: response("Not found"),
    409: response("Conflict"),
    429: response("Rate limit exceeded"),
    500: response("Internal server error"),
  };
}

function noContentResponse() {
  return {
    description: "Deleted",
  };
}

function jsonResponse(schemaRef) {
  return {
    description: "Success",
    content: {
      "application/json": {
        schema: { $ref: `#/components/schemas/${schemaRef}` },
      },
    },
  };
}

function requestBody(schemaRef) {
  return {
    required: true,
    content: {
      "application/json": {
        schema: { $ref: `#/components/schemas/${schemaRef}` },
      },
    },
  };
}

function security(authMode = "dual-token") {
  if (authMode === "api-key") {
    return [{ ApiKey: [] }];
  }
  return [{ AuthToken: [], AccessToken: [] }];
}

function securitySchemes() {
  return {
    AuthToken: {
      type: "http",
      scheme: "bearer",
      bearerFormat: "JWT",
    },
    AccessToken: {
      type: "apiKey",
      in: "header",
      name: "Access-Token",
    },
    ApiKey: {
      type: "apiKey",
      in: "header",
      name: "X-API-Key",
    },
  };
}

function schemas() {
  const requestId = { type: "string", format: "uuid", description: "Server-owned request correlation id." };
  const id = { type: "string", minLength: 1 };
  const int64 = {
    type: "string",
    format: "int64",
    pattern: "^[0-9]+$",
    "x-sdkwork-int64-string": true,
    "x-sdkwork-rust-type": "i64",
  };
  const pageInfo = object(["page", "pageSize", "totalItems", "totalPages"], {
    page: { type: "integer", minimum: 1 },
    pageSize: { type: "integer", minimum: 1, maximum: 200 },
    totalItems: { type: "integer", minimum: 0 },
    totalPages: { type: "integer", minimum: 0 },
  });
  const envelope = (name, itemRef) => ({
    type: "object",
    additionalProperties: false,
    required: ["items", "pageInfo", "requestId"],
    properties: {
      items: { type: "array", items: { $ref: `#/components/schemas/${itemRef}` } },
      pageInfo: { $ref: "#/components/schemas/PageInfo" },
      requestId,
    },
    "x-sdkwork-schema-name": name,
  });
  const metadata = { type: "object", additionalProperties: true };
  const pushData = { type: "object", additionalProperties: { type: "string" } };
  const audienceKind = { type: "string", enum: ["all_users", "tenant", "organization", "role", "user_segment", "explicit_users"] };
  const notificationPriority = { type: "string", enum: ["low", "normal", "high", "urgent"] };
  const notificationStatus = { type: "string", enum: ["unread", "read", "archived"] };
  const announcementStatus = { type: "string", enum: ["draft", "scheduled", "published", "expired", "cancelled"] };
  const pushStatus = { type: "string", enum: ["accepted", "queued", "sent", "delivered", "failed", "opened", "cancelled", "expired"] };
  const verificationChallengeStatus = { type: "string", enum: ["pending", "verified", "failed", "locked", "expired"] };
  const directChannel = { type: "string", enum: ["sms", "email"] };
  /**
   * Email provider catalog. Providers are grouped as (a) consumer mailbox
   * services configured through SMTP/IMAP/POP3 presets, (b) cloud delivery
   * APIs, and (c) the generic SMTP fallback. The list is the wire authority for
   * `messaging_email_account.provider` and must stay in sync with
   * `database/migrations/postgres/0006_email_provider_expansion.up.sql`.
   */
  const emailProvider = {
    type: "string",
    enum: [
      "smtp",
      "enterprise_mail",
      "tencent_exmail",
      "aliyun_mail",
      "netease_qiye",
      "mail_263",
      "coremail",
      "lark_mail",
      "exchange_online",
      "exchange_cn",
      "sohu_mail",
      "huawei_mail",
      "sina_mail",
      "google_workspace",
      "aliyun",
      "tencent",
      "tencent_mail",
      "mail_139",
      "gmail",
      "microsoft",
      "sendgrid",
      "mailgun",
      "amazon_ses",
      "postmark",
      "resend",
    ],
  };

  return {
    ProblemDetail: {
      type: "object",
      additionalProperties: true,
      required: ["type", "title", "status"],
      properties: {
        type: { type: "string", format: "uri-reference" },
        title: { type: "string" },
        status: { type: "integer", minimum: 100, maximum: 599 },
        detail: { type: "string" },
        requestId,
      },
    },
    PageInfo: pageInfo,
    MessagingNotification: object(["id", "title", "body", "priority", "status", "createdAt"], {
      id,
      title: { type: "string", minLength: 1, maxLength: 256 },
      body: { type: "string", minLength: 1 },
      category: { type: "string" },
      priority: notificationPriority,
      status: notificationStatus,
      actionUrl: { type: "string", format: "uri-reference" },
      metadata,
      createdAt: { type: "string", format: "date-time" },
      readAt: { type: "string", format: "date-time" },
    }),
    MessagingNotificationCreateRequest: object(["recipientUserIds", "title", "body"], {
      recipientUserIds: { type: "array", minItems: 1, items: int64 },
      title: { type: "string", minLength: 1, maxLength: 256 },
      body: { type: "string", minLength: 1 },
      category: { type: "string" },
      priority: notificationPriority,
      actionUrl: { type: "string", format: "uri-reference" },
      metadata,
    }),
    MessagingNotificationResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingNotification" },
      requestId,
    }),
    MessagingNotificationReceiptResponse: object(["notificationId", "status", "requestId"], {
      notificationId: id,
      status: notificationStatus,
      requestId,
    }),
    MessagingNotificationListResponse: envelope("MessagingNotificationListResponse", "MessagingNotification"),
    MessagingAnnouncement: object(["id", "title", "body", "status"], {
      id,
      title: { type: "string", minLength: 1, maxLength: 256 },
      body: { type: "string", minLength: 1 },
      severity: { type: "string", enum: ["info", "success", "warning", "critical"] },
      status: announcementStatus,
      requireAck: { type: "boolean" },
      publishAt: { type: "string", format: "date-time" },
      expireAt: { type: "string", format: "date-time" },
      acknowledgedAt: { type: "string", format: "date-time" },
      metadata,
    }),
    MessagingAnnouncementPublishRequest: object(["title", "body", "audiences"], {
      title: { type: "string", minLength: 1, maxLength: 256 },
      body: { type: "string", minLength: 1 },
      severity: { type: "string", enum: ["info", "success", "warning", "critical"] },
      requireAck: { type: "boolean" },
      publishAt: { type: "string", format: "date-time" },
      expireAt: { type: "string", format: "date-time" },
      audiences: {
        type: "array",
        minItems: 1,
        items: { $ref: "#/components/schemas/MessagingAudience" },
      },
      metadata,
    }),
    MessagingAudience: object(["kind", "value"], {
      kind: audienceKind,
      value: { type: "string", minLength: 1 },
    }),
    MessagingAnnouncementResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingAnnouncement" },
      requestId,
    }),
    MessagingAnnouncementReceiptResponse: object(["announcementId", "acknowledged", "requestId"], {
      announcementId: id,
      acknowledged: { type: "boolean" },
      requestId,
    }),
    MessagingAnnouncementListResponse: envelope("MessagingAnnouncementListResponse", "MessagingAnnouncement"),
    MessagingPushDeviceRegisterRequest: object(["deviceKey", "platform", "provider", "token"], {
      deviceKey: { type: "string", minLength: 1, maxLength: 192 },
      platform: { type: "string", enum: ["ios", "android", "web"] },
      provider: { type: "string", enum: ["apns", "fcm", "web_push", "vendor"] },
      token: { type: "string", minLength: 1, writeOnly: true, "x-sensitive": true },
      appVersion: { type: "string" },
      locale: { type: "string" },
      timezone: { type: "string" },
    }),
    MessagingPushDeviceResponse: object(["deviceId", "enabled", "requestId"], {
      deviceId: id,
      enabled: { type: "boolean" },
      requestId,
    }),
    MessagingPushDeviceUnregisterResponse: object(["deviceId", "removed", "requestId"], {
      deviceId: id,
      removed: { type: "boolean" },
      requestId,
    }),
    MessagingPushMessage: object(["id", "title", "body", "status"], {
      id,
      title: { type: "string", minLength: 1, maxLength: 256 },
      body: { type: "string", minLength: 1 },
      status: pushStatus,
      badge: { type: "integer", minimum: 0 },
      collapseKey: { type: "string" },
      data: pushData,
      scheduledAt: { type: "string", format: "date-time" },
      createdAt: { type: "string", format: "date-time" },
    }),
    MessagingPushMessageSendRequest: object(["recipientUserIds", "title", "body"], {
      recipientUserIds: { type: "array", minItems: 1, items: int64 },
      title: { type: "string", minLength: 1, maxLength: 256 },
      body: { type: "string", minLength: 1 },
      badge: { type: "integer", minimum: 0 },
      collapseKey: { type: "string" },
      data: pushData,
      scheduledAt: { type: "string", format: "date-time" },
    }),
    MessagingPushMessageResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingPushMessage" },
      requestId,
    }),
    MessagingPushMessageListResponse: envelope("MessagingPushMessageListResponse", "MessagingPushMessage"),
    MessagingOutboundMessage: object(["id", "channel", "targetMasked", "body", "status"], {
      id,
      channel: directChannel,
      targetMasked: { type: "string", readOnly: true },
      subject: { type: "string" },
      body: { type: "string", minLength: 1 },
      status: pushStatus,
      createdAt: { type: "string", format: "date-time" },
    }),
    MessagingOutboundMessageSendRequest: object(["channel", "target", "body"], {
      channel: directChannel,
      target: { type: "string", minLength: 1, writeOnly: true, "x-sensitive": true },
      subject: { type: "string" },
      body: { type: "string", minLength: 1 },
      payload: metadata,
      scenario: { type: "string", maxLength: 64 },
      templateCode: { type: "string", maxLength: 160 },
      provider: { type: "string", maxLength: 64 },
    }),
    MessagingOutboundMessageResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingOutboundMessage" },
      requestId,
    }),
    MessagingOutboundMessageListResponse: envelope("MessagingOutboundMessageListResponse", "MessagingOutboundMessage"),
    MessagingSendAttempt: object(["id", "status", "createdAt"], {
      id,
      provider: { type: "string" },
      providerMessageId: { type: "string" },
      status: { type: "string", enum: ["accepted", "queued", "sent", "delivered", "failed", "opened", "cancelled", "expired"] },
      errorCode: { type: "string" },
      errorMessage: { type: "string" },
      sentAt: { type: "string", format: "date-time" },
      deliveredAt: { type: "string", format: "date-time" },
      failedAt: { type: "string", format: "date-time" },
      createdAt: { type: "string", format: "date-time" },
    }),
    MessagingSendRecord: object(["id", "channel", "targetMasked", "bodyPreview", "status", "scenario", "attemptCount", "createdAt"], {
      id,
      channel: directChannel,
      targetMasked: { type: "string" },
      subject: { type: "string" },
      body: { type: "string" },
      bodyText: { type: "string" },
      bodyPreview: { type: "string" },
      status: { type: "string", enum: ["accepted", "queued", "sent", "delivered", "failed", "opened", "cancelled", "expired"] },
      scenario: { type: "string", minLength: 1, maxLength: 64 },
      templateCode: { type: "string", maxLength: 160 },
      provider: { type: "string" },
      providerMessageId: { type: "string" },
      errorCode: { type: "string" },
      errorMessage: { type: "string" },
      attemptCount: { type: "integer", minimum: 0 },
      createdAt: { type: "string", format: "date-time" },
      sentAt: { type: "string", format: "date-time" },
      deliveredAt: { type: "string", format: "date-time" },
      failedAt: { type: "string", format: "date-time" },
      payload: { type: "object", additionalProperties: true },
      attempts: {
        type: "array",
        items: { $ref: "#/components/schemas/MessagingSendAttempt" },
      },
    }),
    MessagingSendRecordListResponse: envelope("MessagingSendRecordListResponse", "MessagingSendRecord"),
    MessagingSendRecordDetailResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingSendRecord" },
      requestId,
    }),
    MessagingDashboardTotals: object(["total", "email", "sms", "delivered", "failed", "pending", "successRate"], {
      total: { type: "integer", minimum: 0 },
      email: { type: "integer", minimum: 0 },
      sms: { type: "integer", minimum: 0 },
      delivered: { type: "integer", minimum: 0 },
      failed: { type: "integer", minimum: 0 },
      pending: { type: "integer", minimum: 0 },
      successRate: { type: "number", minimum: 0, maximum: 1 },
    }),
    MessagingDashboardChannel: object(["channel", "total", "delivered", "failed", "pending"], {
      channel: directChannel,
      total: { type: "integer", minimum: 0 },
      delivered: { type: "integer", minimum: 0 },
      failed: { type: "integer", minimum: 0 },
      pending: { type: "integer", minimum: 0 },
    }),
    MessagingDashboardStatus: object(["status", "count"], {
      status: { type: "string", enum: ["accepted", "queued", "sent", "delivered", "failed", "opened", "cancelled", "expired"] },
      count: { type: "integer", minimum: 0 },
    }),
    MessagingDashboardScenario: object(["scenario", "channel", "total", "failed"], {
      scenario: { type: "string", minLength: 1, maxLength: 64 },
      channel: directChannel,
      total: { type: "integer", minimum: 0 },
      failed: { type: "integer", minimum: 0 },
    }),
    MessagingDashboardProvider: object(["provider", "channel", "total", "failed"], {
      provider: { type: "string", minLength: 1 },
      channel: directChannel,
      total: { type: "integer", minimum: 0 },
      failed: { type: "integer", minimum: 0 },
    }),
    MessagingDashboardTrendPoint: object(["date", "email", "sms", "delivered", "failed"], {
      date: { type: "string", pattern: "^[0-9]{4}-[0-9]{2}-[0-9]{2}$" },
      email: { type: "integer", minimum: 0 },
      sms: { type: "integer", minimum: 0 },
      delivered: { type: "integer", minimum: 0 },
      failed: { type: "integer", minimum: 0 },
    }),
    MessagingDashboardSummary: object(["rangeDays", "from", "to", "totals", "byChannel", "byStatus", "byScenario", "byProvider", "trend", "recentFailures"], {
      rangeDays: { type: "integer", minimum: 1, maximum: 365 },
      from: { type: "string", format: "date-time" },
      to: { type: "string", format: "date-time" },
      totals: { $ref: "#/components/schemas/MessagingDashboardTotals" },
      byChannel: { type: "array", items: { $ref: "#/components/schemas/MessagingDashboardChannel" } },
      byStatus: { type: "array", items: { $ref: "#/components/schemas/MessagingDashboardStatus" } },
      byScenario: { type: "array", items: { $ref: "#/components/schemas/MessagingDashboardScenario" } },
      byProvider: { type: "array", items: { $ref: "#/components/schemas/MessagingDashboardProvider" } },
      trend: { type: "array", items: { $ref: "#/components/schemas/MessagingDashboardTrendPoint" } },
      recentFailures: { type: "array", items: { $ref: "#/components/schemas/MessagingSendRecord" } },
    }),
    MessagingVerificationCodeCreateRequest: object(["sceneCode", "target"], {
      sceneCode: { type: "string", minLength: 1, maxLength: 160 },
      target: { type: "string", minLength: 1, writeOnly: true, "x-sensitive": true },
      channel: directChannel,
    }),
    MessagingVerificationCodeResponse: object(["codeId", "expiresAt", "requestId"], {
      codeId: id,
      expiresAt: { type: "string", format: "date-time" },
      status: verificationChallengeStatus,
      requestId,
    }),
    MessagingVerificationCodeVerifyRequest: object(["codeId", "code"], {
      codeId: id,
      code: { type: "string", minLength: 4, maxLength: 12, writeOnly: true, "x-sensitive": true },
    }),
    MessagingVerificationCodeVerifyResponse: object(["verified", "status", "requestId"], {
      verified: { type: "boolean" },
      status: verificationChallengeStatus,
      remainingAttempts: { type: "integer", minimum: 0 },
      requestId,
    }),
    MessagingVerificationPolicy: object(["id", "sceneCode", "channel", "ttlSeconds", "maxAttempts", "enabled", "version"], {
      id,
      sceneCode: { type: "string", minLength: 1, maxLength: 160 },
      channel: directChannel,
      ttlSeconds: { type: "integer", minimum: 30 },
      maxAttempts: { type: "integer", minimum: 1, maximum: 20 },
      messageSubject: { type: "string" },
      messageBodyPattern: { type: "string", minLength: 1 },
      enabled: { type: "boolean" },
      version: int64,
    }),
    MessagingVerificationPolicyUpdateRequest: object(["messageBodyPattern", "expectedVersion"], {
      ttlSeconds: { type: "integer", minimum: 30 },
      maxAttempts: { type: "integer", minimum: 1, maximum: 20 },
      messageSubject: { type: "string" },
      messageBodyPattern: { type: "string", minLength: 1 },
      enabled: { type: "boolean" },
      expectedVersion: int64,
    }),
    MessagingVerificationPolicyResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingVerificationPolicy" },
      requestId,
    }),
    MessagingVerificationPolicyListResponse: envelope("MessagingVerificationPolicyListResponse", "MessagingVerificationPolicy"),
    MessagingSmsAccount: object(["id", "name", "provider", "hasSecret", "enabled", "providerAccountId", "providerAccountReady", "version"], {
      id,
      name: { type: "string", minLength: 1, maxLength: 128 },
      provider: { type: "string", enum: ["aliyun", "tencent", "huawei", "yuntongxun", "submail", "chuanglan", "twilio", "generic_http"] },
      config: { type: "object", additionalProperties: true },
      hasSecret: { type: "boolean" },
      keyDisplayMasked: { type: "string", readOnly: true },
      enabled: { type: "boolean" },
      // Null until the account is bound to an IAM cloud account. Signatures may
      // override it with their own binding.
      providerAccountId: {
        anyOf: [
          { type: "string", minLength: 1, maxLength: 128 },
          { type: "null" },
        ],
      },
      providerAccountReady: { type: "boolean" },
      createdAt: { type: "string", format: "date-time" },
      updatedAt: { type: "string", format: "date-time" },
      version: int64,
    }),
    MessagingSmsAccountCreateRequest: object(["name", "provider", "config", "enabled"], {
      name: { type: "string", minLength: 1, maxLength: 128 },
      provider: { type: "string", enum: ["aliyun", "tencent", "huawei", "yuntongxun", "submail", "chuanglan", "twilio", "generic_http"] },
      config: { type: "object", additionalProperties: true },
      secret: { type: "string", writeOnly: true, "x-sensitive": true },
      enabled: { type: "boolean" },
      providerAccountId: {
        anyOf: [
          { type: "string", minLength: 1, maxLength: 128 },
          { type: "null" },
        ],
      },
    }),
    MessagingSmsAccountUpdateRequest: object(["name", "provider", "config", "enabled", "expectedVersion"], {
      name: { type: "string", minLength: 1, maxLength: 128 },
      provider: { type: "string", enum: ["aliyun", "tencent", "huawei", "yuntongxun", "submail", "chuanglan", "twilio", "generic_http"] },
      config: { type: "object", additionalProperties: true },
      secret: { type: "string", writeOnly: true, "x-sensitive": true },
      enabled: { type: "boolean" },
      // Omit to keep the binding; empty string clears it.
      providerAccountId: {
        anyOf: [
          { type: "string", maxLength: 128 },
          { type: "null" },
        ],
      },
      expectedVersion: int64,
    }),
    MessagingSmsAccountResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingSmsAccount" },
      requestId,
    }),
    MessagingSmsAccountListResponse: envelope("MessagingSmsAccountListResponse", "MessagingSmsAccount"),
    MessagingSmsSignature: object(["id", "accountId", "accountName", "signName", "enabled", "providerAccountId", "providerAccountReady", "isDefault", "version"], {
      id,
      accountId: id,
      accountName: { type: "string", minLength: 1 },
      signName: { type: "string", minLength: 1, maxLength: 64 },
      enabled: { type: "boolean" },
      // Null until the operator binds this signature to an IAM cloud account.
      providerAccountId: {
        anyOf: [
          { type: "string", minLength: 1, maxLength: 128 },
          { type: "null" },
        ],
      },
      providerAccountReady: { type: "boolean" },
      // The installation default: the chain head an operator edits first.
      isDefault: { type: "boolean" },
      createdAt: { type: "string", format: "date-time" },
      updatedAt: { type: "string", format: "date-time" },
      version: int64,
    }),
    MessagingSmsSignatureCreateRequest: object(["accountId", "signName", "enabled"], {
      accountId: id,
      signName: { type: "string", minLength: 1, maxLength: 64 },
      enabled: { type: "boolean" },
      providerAccountId: {
        anyOf: [
          { type: "string", minLength: 1, maxLength: 128 },
          { type: "null" },
        ],
      },
    }),
    MessagingSmsSignatureUpdateRequest: object(["signName", "enabled", "expectedVersion"], {
      signName: { type: "string", minLength: 1, maxLength: 64 },
      enabled: { type: "boolean" },
      // Omit to keep the binding; empty string clears it.
      providerAccountId: {
        anyOf: [
          { type: "string", maxLength: 128 },
          { type: "null" },
        ],
      },
      expectedVersion: int64,
    }),
    MessagingSmsSignatureResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingSmsSignature" },
      requestId,
    }),
    MessagingSmsSignatureListResponse: envelope("MessagingSmsSignatureListResponse", "MessagingSmsSignature"),
    MessagingSmsSendRuleStep: object(["signatureId", "accountId", "accountName", "signName", "identityEnabled", "accountEnabled", "hasSecret", "stepEnabled", "providerAccountId", "credentialsReady"], {
      signatureId: id,
      accountId: id,
      accountName: { type: "string", minLength: 1 },
      signName: { type: "string", minLength: 1, maxLength: 64 },
      identityEnabled: { type: "boolean" },
      accountEnabled: { type: "boolean" },
      hasSecret: { type: "boolean" },
      stepEnabled: { type: "boolean" },
      providerAccountId: {
        anyOf: [
          { type: "string", minLength: 1, maxLength: 128 },
          { type: "null" },
        ],
      },
      // True when this step can obtain credentials (cloud account or local).
      credentialsReady: { type: "boolean" },
    }),
    MessagingSmsSendRule: object(["scenario", "chain", "enabled", "version"], {
      scenario: { type: "string", enum: ["default", "verification_code", "system_notification", "marketing"] },
      chain: {
        type: "array",
        items: { $ref: "#/components/schemas/MessagingSmsSendRuleStep" },
      },
      enabled: { type: "boolean" },
      updatedAt: { type: "string", format: "date-time" },
      version: int64,
    }),
    MessagingSmsSendRuleStepUpdate: object(["signatureId", "enabled"], {
      signatureId: id,
      enabled: { type: "boolean" },
    }),
    MessagingSmsSendRuleUpdateRequest: object(["steps", "enabled", "expectedVersion"], {
      steps: {
        type: "array",
        maxItems: 50,
        items: { $ref: "#/components/schemas/MessagingSmsSendRuleStepUpdate" },
      },
      enabled: { type: "boolean" },
      expectedVersion: int64,
    }),
    MessagingSmsSendRuleResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingSmsSendRule" },
      requestId,
    }),
    MessagingSmsSendRuleListResponse: envelope("MessagingSmsSendRuleListResponse", "MessagingSmsSendRule"),
    MessagingEmailAccount: object(["id", "name", "provider", "hasSecret", "enabled", "receiveEnabled", "providerAccountId", "providerAccountReady", "version"], {
      id,
      name: { type: "string", minLength: 1, maxLength: 128 },
      provider: emailProvider,
      config: { type: "object", additionalProperties: true },
      hasSecret: { type: "boolean" },
      keyDisplayMasked: { type: "string", readOnly: true },
      enabled: { type: "boolean" },
      receiveEnabled: { type: "boolean" },
      // Null until the account is bound to an IAM cloud account.
      providerAccountId: {
        anyOf: [
          { type: "string", minLength: 1, maxLength: 128 },
          { type: "null" },
        ],
      },
      providerAccountReady: { type: "boolean" },
      createdAt: { type: "string", format: "date-time" },
      updatedAt: { type: "string", format: "date-time" },
      version: int64,
    }),
    MessagingEmailAccountCreateRequest: object(["name", "provider", "config", "enabled"], {
      name: { type: "string", minLength: 1, maxLength: 128 },
      provider: emailProvider,
      config: { type: "object", additionalProperties: true },
      secret: { type: "string", writeOnly: true, "x-sensitive": true },
      enabled: { type: "boolean" },
      receiveEnabled: { type: "boolean" },
      providerAccountId: {
        anyOf: [
          { type: "string", minLength: 1, maxLength: 128 },
          { type: "null" },
        ],
      },
    }),
    MessagingEmailAccountUpdateRequest: object(["name", "provider", "config", "enabled", "expectedVersion"], {
      name: { type: "string", minLength: 1, maxLength: 128 },
      provider: emailProvider,
      config: { type: "object", additionalProperties: true },
      secret: { type: "string", writeOnly: true, "x-sensitive": true },
      enabled: { type: "boolean" },
      receiveEnabled: { type: "boolean" },
      // Omit to keep the binding; empty string clears it.
      providerAccountId: {
        anyOf: [
          { type: "string", maxLength: 128 },
          { type: "null" },
        ],
      },
      expectedVersion: int64,
    }),
    MessagingEmailAccountResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingEmailAccount" },
      requestId,
    }),
    MessagingEmailAccountListResponse: envelope("MessagingEmailAccountListResponse", "MessagingEmailAccount"),
    MessagingProviderInitializeResponse: object(["accepted"], {
      accepted: { type: "boolean" },
      resourceId: id,
      status: { type: "string", enum: ["created", "initialized"] },
      identityId: id,
      rulesEnsured: { type: "integer", minimum: 0 },
    }),
    MessagingEmailSender: object(["id", "accountId", "accountName", "fromAddress", "enabled", "version"], {
      id,
      accountId: id,
      accountName: { type: "string", minLength: 1 },
      fromAddress: { type: "string", minLength: 3, maxLength: 320 },
      fromName: { type: "string", maxLength: 192 },
      enabled: { type: "boolean" },
      createdAt: { type: "string", format: "date-time" },
      updatedAt: { type: "string", format: "date-time" },
      version: int64,
    }),
    MessagingEmailSenderCreateRequest: object(["accountId", "fromAddress", "enabled"], {
      accountId: id,
      fromAddress: { type: "string", minLength: 3, maxLength: 320 },
      fromName: { type: "string", maxLength: 192 },
      enabled: { type: "boolean" },
    }),
    MessagingEmailSenderUpdateRequest: object(["fromAddress", "enabled", "expectedVersion"], {
      fromAddress: { type: "string", minLength: 3, maxLength: 320 },
      fromName: { type: "string", maxLength: 192 },
      enabled: { type: "boolean" },
      expectedVersion: int64,
    }),
    MessagingEmailSenderResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingEmailSender" },
      requestId,
    }),
    MessagingEmailSenderListResponse: envelope("MessagingEmailSenderListResponse", "MessagingEmailSender"),
    MessagingEmailSendRuleStep: object(["senderId", "accountId", "accountName", "fromAddress", "identityEnabled", "accountEnabled", "hasSecret", "stepEnabled", "providerAccountId", "credentialsReady"], {
      senderId: id,
      accountId: id,
      accountName: { type: "string", minLength: 1 },
      fromAddress: { type: "string", minLength: 3, maxLength: 320 },
      fromName: { type: "string", maxLength: 192 },
      identityEnabled: { type: "boolean" },
      accountEnabled: { type: "boolean" },
      hasSecret: { type: "boolean" },
      stepEnabled: { type: "boolean" },
      providerAccountId: {
        anyOf: [
          { type: "string", minLength: 1, maxLength: 128 },
          { type: "null" },
        ],
      },
      credentialsReady: { type: "boolean" },
    }),
    MessagingEmailSendRule: object(["scenario", "chain", "enabled", "version"], {
      scenario: { type: "string", enum: ["default", "verification_code", "system_notification", "marketing"] },
      chain: {
        type: "array",
        items: { $ref: "#/components/schemas/MessagingEmailSendRuleStep" },
      },
      enabled: { type: "boolean" },
      updatedAt: { type: "string", format: "date-time" },
      version: int64,
    }),
    MessagingEmailSendRuleStepUpdate: object(["senderId", "enabled"], {
      senderId: id,
      enabled: { type: "boolean" },
    }),
    MessagingEmailSendRuleUpdateRequest: object(["steps", "enabled", "expectedVersion"], {
      steps: {
        type: "array",
        maxItems: 50,
        items: { $ref: "#/components/schemas/MessagingEmailSendRuleStepUpdate" },
      },
      enabled: { type: "boolean" },
      expectedVersion: int64,
    }),
    MessagingEmailSendRuleResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingEmailSendRule" },
      requestId,
    }),
    MessagingEmailSendRuleListResponse: envelope("MessagingEmailSendRuleListResponse", "MessagingEmailSendRule"),
    MessagingTemplate: object(["id", "channel", "templateCode", "name", "content", "approvalStatus", "status", "version"], {
      id,
      channel: directChannel,
      templateCode: { type: "string", minLength: 1, maxLength: 128 },
      name: { type: "string", minLength: 1, maxLength: 192 },
      subject: { type: "string" },
      content: { type: "string", minLength: 1 },
      variables: { type: "array", items: { type: "string" } },
      approvalStatus: { type: "string", enum: ["not_applicable", "pending", "approved", "rejected"] },
      approvalNote: { type: "string" },
      status: { type: "string", enum: ["draft", "active", "disabled"] },
      version: int64,
      createdAt: { type: "string", format: "date-time" },
      updatedAt: { type: "string", format: "date-time" },
      createdBy: { type: "string" },
    }),
    MessagingTemplateCreateRequest: object(["channel", "templateCode", "name", "content"], {
      channel: directChannel,
      templateCode: { type: "string", minLength: 1, maxLength: 128 },
      name: { type: "string", minLength: 1, maxLength: 192 },
      subject: { type: "string" },
      content: { type: "string", minLength: 1 },
      variables: { type: "array", items: { type: "string" } },
      approvalStatus: { type: "string", enum: ["not_applicable", "pending", "approved", "rejected"] },
      approvalNote: { type: "string" },
      status: { type: "string", enum: ["draft", "active", "disabled"] },
    }),
    MessagingTemplateUpdateRequest: object(["name", "content", "expectedVersion"], {
      name: { type: "string", minLength: 1, maxLength: 192 },
      subject: { type: "string" },
      content: { type: "string", minLength: 1 },
      variables: { type: "array", items: { type: "string" } },
      approvalStatus: { type: "string", enum: ["not_applicable", "pending", "approved", "rejected"] },
      approvalNote: { type: "string" },
      status: { type: "string", enum: ["draft", "active", "disabled"] },
      expectedVersion: int64,
    }),
    MessagingTemplateResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingTemplate" },
      requestId,
    }),
    MessagingTemplateListResponse: envelope("MessagingTemplateListResponse", "MessagingTemplate"),
    MessagingTemplateProviderBinding: object(["provider", "syncStatus", "version"], {
      provider: { type: "string", minLength: 1, maxLength: 64 },
      providerTemplateId: { type: "string", maxLength: 192 },
      providerTemplateName: { type: "string", maxLength: 192 },
      syncStatus: { type: "string", enum: ["not_synced", "pending_approval", "synced", "failed"] },
      syncMessage: { type: "string", maxLength: 512 },
      lastSyncedAt: { type: "string", format: "date-time" },
      version: int64,
    }),
    MessagingTemplateProviderListResponse: envelope("MessagingTemplateProviderListResponse", "MessagingTemplateProviderBinding"),
    MessagingTemplateProviderResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingTemplateProviderBinding" },
      requestId,
    }),
    MessagingTemplateProviderSyncRequest: object([], {
      providers: { type: "array", maxItems: 32, items: { type: "string", minLength: 1, maxLength: 64 } },
      overwrite: { type: "boolean" },
    }),
    MessagingTemplateProviderSyncResult: object(["synced", "pendingApproval", "items"], {
      synced: { type: "integer", minimum: 0 },
      pendingApproval: { type: "integer", minimum: 0 },
      items: { type: "array", items: { $ref: "#/components/schemas/MessagingTemplateProviderBinding" } },
    }),
    MessagingTemplateProviderSyncResponse: object(["item", "requestId"], {
      item: { $ref: "#/components/schemas/MessagingTemplateProviderSyncResult" },
      requestId,
    }),
    MessagingTemplateProviderUpdateRequest: object([], {
      providerTemplateId: { type: "string", maxLength: 192 },
      providerTemplateName: { type: "string", maxLength: 192 },
      syncStatus: { type: "string", enum: ["not_synced", "pending_approval", "synced", "failed"] },
    }),
  };
}

function object(required, properties) {
  return {
    type: "object",
    additionalProperties: false,
    required,
    properties,
  };
}

function collectSchemaRefs(value, refs = new Set()) {
  if (!value || typeof value !== "object") {
    return refs;
  }

  if (typeof value.$ref === "string") {
    const match = value.$ref.match(/^#\/components\/schemas\/(.+)$/u);
    if (match) {
      refs.add(match[1]);
    }
  }

  for (const nested of Object.values(value)) {
    collectSchemaRefs(nested, refs);
  }

  return refs;
}

function schemasForFamily(family) {
  const allSchemas = { ...schemas(), ...pushSchemas() };
  const pending = ["ProblemDetail"];

  for (const routeItem of family.routes) {
    if (routeItem.requestSchema) {
      pending.push(routeItem.requestSchema);
    }
    pending.push(routeItem.responseSchema);
  }

  const selected = new Set();
  while (pending.length > 0) {
    const schemaName = pending.pop();
    if (!schemaName || selected.has(schemaName)) {
      continue;
    }
    const schema = allSchemas[schemaName];
    if (!schema) {
      throw new Error(`Schema ${schemaName} is referenced by ${family.family} but is not declared`);
    }
    selected.add(schemaName);
    for (const referencedSchema of collectSchemaRefs(schema)) {
      if (!selected.has(referencedSchema)) {
        pending.push(referencedSchema);
      }
    }
  }

  return Object.fromEntries([...selected].sort().map((schemaName) => [schemaName, allSchemas[schemaName]]));
}

function operation(family, routeItem) {
  const authMode = routeItem.auth ?? family.auth;
  const credentialEntryBootstrap = authMode === "credential-entry-bootstrap";
  const operationPermission = routeItem.permission
    ?? (family.auth === "api-key"
      ? (routeItem.method === "GET" ? "push.read" : "push.send")
      : family.apiAuthority === "sdkwork-messaging-backend-api"
        && routeItem.path.startsWith("/backend/v3/api/messaging/push/")
        ? (routeItem.method === "GET" ? "messaging.pushMessages.get" : "messaging.pushMessages.post")
        : `${routeItem.resource}.${routeItem.method.toLowerCase()}`);
  const op = {
    tags: [family.tag],
    summary: routeItem.operationId,
    operationId: routeItem.operationId,
    parameters: [
      ...routeItem.parameters,
      ...(routeItem.idempotent ? [idempotencyHeaderParameter()] : []),
      ...(routeItem.method === "GET" && routeItem.pageable ? pageParameters() : []),
    ],
    responses:
      routeItem.method === "DELETE"
        ? {
            204: noContentResponse(),
            ...problemResponses(),
          }
        : {
            200: jsonResponse(routeItem.responseSchema),
            ...problemResponses(),
          },
    security: credentialEntryBootstrap ? [{ AccessToken: [] }] : security(authMode),
    "x-sdkwork-auth-mode": authMode,
    ...(credentialEntryBootstrap ? { "x-sdkwork-forbid-credential-headers": true } : {}),
    "x-sdkwork-owner": OWNER,
    "x-sdkwork-api-authority": family.apiAuthority,
    "x-sdkwork-domain": family.domain,
    "x-sdkwork-resource": routeItem.resource,
    ...(credentialEntryBootstrap
      ? {}
      : {
          "x-sdkwork-permission": operationPermission,
        }),
    "x-sdkwork-tenant-scope": "tenant",
    "x-sdkwork-data-scope": "organization",
    "x-sdkwork-audit-event": routeItem.auditEvent,
    "x-sdkwork-idempotent": routeItem.idempotent,
    "x-sdkwork-deployment": "all",
    "x-sdkwork-source": `crates/${family.routeCrate}`,
    "x-sdkwork-source-route-crate": family.routeCrate,
    "x-sdkwork-server-request-id": true,
  };
  if (routeItem.requestSchema) {
    op.requestBody = requestBody(routeItem.requestSchema);
  }
  return op;
}

function buildOpenApi(family) {
  const paths = {};
  for (const routeItem of family.routes) {
    paths[routeItem.path] = {
      ...(paths[routeItem.path] ?? {}),
      [routeItem.method.toLowerCase()]: operation(family, routeItem),
    };
  }
  return {
    openapi: "3.1.2",
    info: {
      title: family.title,
      version: VERSION,
      description: family.description,
      "x-sdkwork-api-authority": family.apiAuthority,
      "x-sdkwork-sdk-family": family.family,
    },
    servers: [
      {
        url: "http://localhost:8080",
        description: "Local sdkwork-messaging runtime",
      },
    ],
    tags: [
      {
        name: family.tag,
        description: `${family.title} resources.`,
        "x-sdk-nested-resource-surface": true,
      },
    ],
    security: security(family.auth),
    paths,
    components: {
      securitySchemes: securitySchemes(),
      schemas: schemasForFamily(family),
    },
  };
}

function routeManifest(family) {
  return {
    schemaVersion: 1,
    kind: "sdkwork.route.manifest",
    packageName: family.routeCrate,
    surface: family.surface,
    owner: OWNER,
    domain: family.domain,
    capability: family.tag,
    apiAuthority: family.apiAuthority,
    sdkFamily: family.family,
    prefix: family.prefix,
    source: {
      crateRoot: `crates/${family.routeCrate}`,
      crateImport: family.routeCrate.replaceAll("-", "_"),
    },
    routes: family.routes.map((routeItem) => ({
      method: routeItem.method,
      path: routeItem.path,
      operationId: routeItem.operationId,
      tags: [family.tag],
      auth: {
        mode: routeItem.auth ?? family.auth,
        required: true,
      },
      handler: {
        module: "crate::handlers",
        name: routeItem.operationId.replaceAll(".", "_"),
      },
      schemas: {
        request: routeItem.requestSchema,
        response: routeItem.responseSchema,
        problem: "ProblemDetail",
      },
      idempotency: {
        required: routeItem.idempotent,
        header: routeItem.idempotent ? "Idempotency-Key" : null,
      },
      ownership: {
        owner: OWNER,
        apiAuthority: family.apiAuthority,
      },
      source: {
        file: "src/lib.rs",
        routeCrate: family.routeCrate,
      },
    })),
  };
}

async function composedPackageVersion(family) {
  try {
    const packageJson = JSON.parse(
      await readFile(path.join(ROOT, "sdks", family, `${family}-typescript`, "package.json"), "utf8"),
    );
    return packageJson.version ?? VERSION;
  } catch {
    return VERSION;
  }
}

async function assembly(family) {
  const packageName = family.packageName;
  const version = await composedPackageVersion(family);
  return {
    schemaVersion: 1,
    sdkFamily: family.family,
    sdkName: family.family,
    packageName,
    transportPackageName: `${family.family}-generated-typescript`,
    typescript: {
      composedRoot: `${family.family}-typescript`,
      composedEntry: `${family.family}-typescript/src/index.ts`,
      transportRoot: `${family.family}-typescript/generated/server-openapi`,
      transportEntry: `${family.family}-typescript/generated/server-openapi/src/index.ts`,
    },
    workspace: family.family,
    title: family.title,
    apiVersion: VERSION,
    openapiVersion: "3.1.2",
    authoritySpec: `openapi/${family.apiAuthority}.openapi.yaml`,
    generationInputSpec: `openapi/${family.apiAuthority}.sdkgen.yaml`,
    derivedSpecs: {
      default: `openapi/${family.apiAuthority}.sdkgen.yaml`,
    },
    sdkOwner: OWNER,
    apiAuthority: family.apiAuthority,
    sdkDependencies: [],
    discoverySurface: {
      sdkTarget: family.sdkType,
      apiPrefix: family.prefix,
      schemaUrl: `${family.prefix.replace(/\/api$/, "")}/openapi.json`,
      generatedProtocols: ["http-openapi"],
      manualTransports: [],
    },
    languages: [
      {
        language: "typescript",
        workspace: `${family.family}-typescript`,
        generationState: "materialized",
        releaseState: "not_published",
        packagePath: `${family.family}-typescript`,
        manifestPath: `${family.family}-typescript/package.json`,
        name: packageName,
        version,
        generatedPath: `${family.family}-typescript/generated/server-openapi`,
      },
    ],
    metadata: {
      managedBy: "sdks/materialize-messaging-v3-openapi-boundaries.mjs",
      standardVersion: "2026-06-06",
    },
  };
}

function component(family) {
  return {
    schemaVersion: 1,
    name: family.family,
    type: "sdk-family",
    domain: family.domain,
    apiAuthority: family.apiAuthority,
    apiPrefix: family.prefix,
    sdkType: family.sdkType,
    languages: ["typescript"],
    generator: {
      package: "@sdkwork/sdk-generator",
      entrypoint: GENERATOR_PATH,
      standardProfile: "sdkwork-v3",
    },
    contracts: {
      sdkDependencies: [],
    },
    auth: {
      mode: family.auth,
      requestIdOwnership: "server",
    },
  };
}

function generateSdkScript(family) {
  return `param(
    [string[]]$Languages = @("typescript"),
    [string]$BaseUrl = "http://localhost:8080",
    [string]$SdkVersion = "1.0.0"
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$FamilyRoot = (Get-Item $ScriptDir).Parent.FullName
$MessagingRoot = (Get-Item $FamilyRoot).Parent.Parent.FullName
$GeneratorPath = "${GENERATOR_PATH}"
$InputPath = Join-Path $FamilyRoot "openapi\\${family.apiAuthority}.sdkgen.yaml"
$SdkName = "${family.family}"
$ApiPrefix = "${family.prefix}"
$PackageName = "${family.packageName}"

if (-not (Test-Path $GeneratorPath)) {
    throw "Canonical SDK generator not found: $GeneratorPath"
}
if (-not (Test-Path $InputPath)) {
    & node (Join-Path $MessagingRoot "sdks\\materialize-messaging-v3-openapi-boundaries.mjs")
}
if (-not (Test-Path $InputPath)) {
    throw "OpenAPI sdkgen input not found: $InputPath"
}

foreach ($LanguageValue in $Languages) {
    foreach ($LanguagePart in "$LanguageValue".Split(",")) {
        $Language = $LanguagePart.Trim()
        if ([string]::IsNullOrWhiteSpace($Language)) {
            continue
        }

        $LanguageWorkspace = Join-Path $FamilyRoot "$SdkName-$Language"
        $OutputPath = Join-Path $LanguageWorkspace "generated\\server-openapi"
        $ResolvedLanguageWorkspace = [System.IO.Path]::GetFullPath($LanguageWorkspace)
        $ResolvedOutputPath = [System.IO.Path]::GetFullPath($OutputPath)
        $LanguageWorkspacePrefix = $ResolvedLanguageWorkspace.TrimEnd([System.IO.Path]::DirectorySeparatorChar, [System.IO.Path]::AltDirectorySeparatorChar) + [System.IO.Path]::DirectorySeparatorChar

        if (-not $ResolvedOutputPath.StartsWith($LanguageWorkspacePrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
            throw "Refusing to clean SDK output outside language workspace: $ResolvedOutputPath"
        }

        if (Test-Path $OutputPath) {
            Remove-Item -LiteralPath $OutputPath -Recurse -Force
        }
        & node $GeneratorPath generate \`
            -i $InputPath \`
            -o $OutputPath \`
            -n $SdkName \`
            -t ${family.sdkType} \`
            -l $Language \`
            --fixed-sdk-version $SdkVersion \`
            --base-url $BaseUrl \`
            --api-prefix $ApiPrefix \`
            --package-name $PackageName \`
            --standard-profile sdkwork-v3 \`
            --sdk-root $FamilyRoot \`
            --sdk-name $SdkName \`
            --no-sync-published-version

        if ($LASTEXITCODE -ne 0) {
            exit $LASTEXITCODE
        }
    }
}
`;
}

function pushSchemas() {
  const id = { type: "string", minLength: 1, maxLength: 128 };
  const requestId = { type: "string", format: "uuid" };
  const int64 = {
    type: "string",
    format: "int64",
    pattern: "^[0-9]+$",
    "x-sdkwork-int64-string": true,
    "x-sdkwork-rust-type": "i64",
  };
  const dateTime = { type: "string", format: "date-time" };
  const jsonObject = { type: "object", additionalProperties: true };
  const stringMap = { type: "object", additionalProperties: { type: "string" } };
  const pushPageInfo = object(["mode", "page", "pageSize", "totalItems", "totalPages", "hasMore"], {
    mode: { type: "string", enum: ["offset"] },
    page: { type: "integer", minimum: 1 },
    pageSize: { type: "integer", minimum: 1, maximum: 200 },
    totalItems: int64,
    totalPages: { type: "integer", minimum: 0 },
    nextCursor: { anyOf: [{ type: "string" }, { type: "null" }] },
    hasMore: { type: "boolean" },
  });
  const pushEnvelope = (name, itemRef) => ({
    type: "object",
    additionalProperties: false,
    required: ["items", "pageInfo", "requestId"],
    properties: {
      items: { type: "array", items: { $ref: `#/components/schemas/${itemRef}` } },
      pageInfo: { $ref: "#/components/schemas/MessagingPushPageInfo" },
      requestId,
    },
    "x-sdkwork-schema-name": name,
  });
  const pushItemResponse = (name, itemRef) =>
    object(["item", "requestId"], {
      item: { $ref: `#/components/schemas/${itemRef}` },
      requestId,
    });
  const credentialField = object(["key", "required", "secret", "description"], {
    key: { type: "string", minLength: 1, maxLength: 64 },
    required: { type: "boolean" },
    secret: { type: "boolean" },
    description: { type: "string", maxLength: 256 },
  });
  const providerCatalogItem = object(
    [
      "code",
      "displayName",
      "protocolFamily",
      "apiOrigin",
      "platforms",
      "deviceTypes",
      "supportsBatch",
      "supportsTopics",
      "supportsScheduled",
      "supportsReceipts",
      "credentialFields",
    ],
    {
      code: { type: "string", minLength: 1, maxLength: 32 },
      displayName: { type: "string", minLength: 1, maxLength: 128 },
      protocolFamily: { type: "string", minLength: 1, maxLength: 64 },
      apiOrigin: { type: "string", format: "uri" },
      platforms: { type: "array", items: { type: "string", minLength: 1 } },
      deviceTypes: { type: "array", items: { type: "string", minLength: 1 } },
      supportsBatch: { type: "boolean" },
      supportsTopics: { type: "boolean" },
      supportsScheduled: { type: "boolean" },
      supportsReceipts: { type: "boolean" },
      credentialFields: { type: "array", items: { $ref: "#/components/schemas/MessagingPushCredentialField" } },
    },
  );
  const application = object(
    ["applicationId", "appKey", "name", "description", "enabled", "createdAt", "updatedAt", "version"],
    {
      applicationId: id,
      appKey: { type: "string", minLength: 1, maxLength: 64 },
      name: { type: "string", minLength: 1, maxLength: 128 },
      description: { type: "string", maxLength: 512 },
      enabled: { type: "boolean" },
      createdAt: dateTime,
      updatedAt: dateTime,
      version: int64,
    },
  );
  const environment = object(
    [
      "environment",
      "enabled",
      "monthlyMessageQuota",
      "rateLimitPerMinute",
      "messageRetentionDays",
      "createdAt",
      "updatedAt",
      "version",
    ],
    {
      environment: { type: "string", enum: ["development", "test", "production"] },
      enabled: { type: "boolean" },
      monthlyMessageQuota: int64,
      rateLimitPerMinute: int64,
      messageRetentionDays: int64,
      createdAt: dateTime,
      updatedAt: dateTime,
      version: int64,
    },
  );
  const credential = object(
    ["credentialId", "name", "kind", "keyPrefix", "scopes", "status", "createdAt"],
    {
      credentialId: id,
      name: { type: "string", minLength: 1, maxLength: 128 },
      kind: { type: "string", enum: ["server"] },
      keyPrefix: { type: "string", minLength: 1, maxLength: 64 },
      scopes: { type: "array", maxItems: 16, items: { type: "string", minLength: 1, maxLength: 64 } },
      status: { type: "string", enum: ["active", "revoked"] },
      lastUsedAt: dateTime,
      revokedAt: dateTime,
      createdAt: dateTime,
      plaintextKey: { type: "string", writeOnly: true, "x-sensitive": true, "x-one-time": true },
    },
  );
  const providerAccount = object(
    [
      "providerAccountId",
      "provider",
      "name",
      "config",
      "hasSecret",
      "enabled",
      "isDefault",
      "createdAt",
      "updatedAt",
      "version",
    ],
    {
      providerAccountId: id,
      provider: { type: "string", minLength: 2, maxLength: 32 },
      name: { type: "string", minLength: 1, maxLength: 128 },
      config: jsonObject,
      hasSecret: { type: "boolean" },
      enabled: { type: "boolean" },
      isDefault: { type: "boolean" },
      createdAt: dateTime,
      updatedAt: dateTime,
      version: int64,
    },
  );
  const endpoint = object(
    [
      "endpointId",
      "externalUserId",
      "deviceKey",
      "platform",
      "deviceType",
      "provider",
      "enabled",
      "optIn",
      "status",
      "topics",
      "createdAt",
      "updatedAt",
    ],
    {
      endpointId: id,
      externalUserId: { type: "string", minLength: 1, maxLength: 128 },
      deviceKey: { type: "string", minLength: 1, maxLength: 192 },
      platform: { type: "string", minLength: 1, maxLength: 32 },
      deviceType: { type: "string", minLength: 1, maxLength: 32 },
      provider: { type: "string", minLength: 2, maxLength: 32 },
      packageName: { type: "string", maxLength: 256 },
      locale: { type: "string", maxLength: 32 },
      timezone: { type: "string", maxLength: 64 },
      appVersion: { type: "string", maxLength: 64 },
      osVersion: { type: "string", maxLength: 96 },
      enabled: { type: "boolean" },
      optIn: { type: "boolean" },
      status: { type: "string", enum: ["active", "invalidated", "unregistered"] },
      topics: { type: "array", maxItems: 20, items: { type: "string", maxLength: 64 } },
      lastSeenAt: dateTime,
      invalidatedAt: dateTime,
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  );
  const template = object(
    [
      "templateId",
      "templateCode",
      "name",
      "defaultOptions",
      "status",
      "createdAt",
      "updatedAt",
      "version",
    ],
    {
      templateId: id,
      templateCode: { type: "string", minLength: 1, maxLength: 64 },
      name: { type: "string", minLength: 1, maxLength: 128 },
      titleTemplate: { type: "string", maxLength: 256 },
      bodyTemplate: { type: "string", maxLength: 4096 },
      defaultOptions: jsonObject,
      status: { type: "string", enum: ["draft", "active", "disabled"] },
      createdAt: dateTime,
      updatedAt: dateTime,
      version: int64,
    },
  );
  const pushOptions = object([], {
    badge: { type: "integer", minimum: 0 },
    sound: { type: "string", maxLength: 128 },
    imageUrl: { type: "string", maxLength: 1024 },
    clickAction: { type: "string", maxLength: 1024 },
    category: { type: "string", maxLength: 64 },
    threadId: { type: "string", maxLength: 128 },
    ttlSeconds: { type: "integer", minimum: 0, maximum: 2592000 },
    collapseKey: { type: "string", maxLength: 64 },
    scheduledAt: dateTime,
    priority: { type: "string", enum: ["low", "normal", "high", "urgent"] },
    silent: { type: "boolean" },
  });
  const target = object(["type"], {
    type: { type: "string", enum: ["all", "user", "users", "topic", "device", "devices"] },
    value: { type: "string", minLength: 1, maxLength: 128 },
    values: { type: "array", minItems: 1, maxItems: 1000, items: { type: "string", minLength: 1, maxLength: 128 } },
  });
  const message = object(
    [
      "messageId",
      "messageKey",
      "data",
      "options",
      "target",
      "status",
      "totalCount",
      "sentCount",
      "deliveredCount",
      "failedCount",
      "openedCount",
      "createdBy",
      "createdAt",
      "updatedAt",
      "version",
      "idempotencyKey",
    ],
    {
      messageId: id,
      messageKey: { type: "string", minLength: 1, maxLength: 64 },
      title: { type: "string", maxLength: 256 },
      body: { type: "string", maxLength: 4096 },
      data: stringMap,
      options: jsonObject,
      target,
      templateCode: { type: "string", maxLength: 64 },
      status: {
        type: "string",
        enum: ["accepted", "scheduled", "queued", "sending", "sent", "partial", "failed", "cancelled", "expired"],
      },
      totalCount: int64,
      sentCount: int64,
      deliveredCount: int64,
      failedCount: int64,
      openedCount: int64,
      failureCode: { type: "string", maxLength: 128 },
      failureMessage: { type: "string", maxLength: 512 },
      scheduledAt: dateTime,
      startedAt: dateTime,
      completedAt: dateTime,
      createdBy: { type: "string", maxLength: 64 },
      createdAt: dateTime,
      updatedAt: dateTime,
      version: int64,
      idempotencyKey: { type: "string", maxLength: 256 },
    },
  );
  const delivery = object(
    [
      "deliveryId",
      "messageId",
      "endpointId",
      "externalUserId",
      "provider",
      "status",
      "attemptCount",
      "queuedAt",
      "createdAt",
      "updatedAt",
    ],
    {
      deliveryId: id,
      messageId: id,
      endpointId: id,
      externalUserId: { type: "string", maxLength: 128 },
      provider: { type: "string", minLength: 2, maxLength: 32 },
      providerMessageId: { type: "string", maxLength: 256 },
      status: {
        type: "string",
        enum: ["accepted", "queued", "sending", "sent", "delivered", "failed", "opened", "clicked", "cancelled", "expired"],
      },
      attemptCount: int64,
      errorCode: { type: "string", maxLength: 128 },
      errorMessage: { type: "string", maxLength: 512 },
      queuedAt: dateTime,
      sentAt: dateTime,
      deliveredAt: dateTime,
      openedAt: dateTime,
      failedAt: dateTime,
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  );
  const usage = object(["period", "accepted", "sent", "delivered", "failed", "opened"], {
    period: { type: "string", pattern: "^[0-9]{4}-[0-9]{2}$" },
    accepted: int64,
    sent: int64,
    delivered: int64,
    failed: int64,
    opened: int64,
  });
  const usageExportDaily = object(
    ["date", "messages", "deliveries", "delivered", "failed"],
    {
      date: { type: "string", pattern: "^[0-9]{4}-[0-9]{2}-[0-9]{2}$" },
      messages: int64,
      deliveries: int64,
      delivered: int64,
      failed: int64,
    },
  );
  const usageExport = object(
    ["period", "generatedAt", "accepted", "sent", "delivered", "failed", "opened", "daily"],
    {
      period: { type: "string", pattern: "^[0-9]{4}-[0-9]{2}$" },
      generatedAt: dateTime,
      accepted: int64,
      sent: int64,
      delivered: int64,
      failed: int64,
      opened: int64,
      daily: { type: "array", maxItems: 31, items: { $ref: "#/components/schemas/MessagingPushUsageExportDaily" } },
    },
  );
  const dashboardBreakdown = object(["key", "total", "sent", "delivered", "failed"], {
    key: { type: "string" },
    total: int64,
    sent: int64,
    delivered: int64,
    failed: int64,
  });
  const dashboardStatus = object(["status", "count"], {
    status: { type: "string" },
    count: int64,
  });
  const dashboard = object(
    [
      "rangeDays",
      "from",
      "to",
      "totalMessages",
      "sentMessages",
      "partialMessages",
      "failedMessages",
      "totalDeliveries",
      "deliveredDeliveries",
      "failedDeliveries",
      "successRate",
      "byProvider",
      "byPlatform",
      "byStatus",
      "recentFailures",
    ],
    {
      rangeDays: { type: "integer", minimum: 1, maximum: 365 },
      from: dateTime,
      to: dateTime,
      totalMessages: int64,
      sentMessages: int64,
      partialMessages: int64,
      failedMessages: int64,
      totalDeliveries: int64,
      deliveredDeliveries: int64,
      failedDeliveries: int64,
      successRate: { type: "number", minimum: 0, maximum: 1 },
      byProvider: { type: "array", items: { $ref: "#/components/schemas/MessagingPushDashboardBreakdown" } },
      byPlatform: { type: "array", items: { $ref: "#/components/schemas/MessagingPushDashboardBreakdown" } },
      byStatus: { type: "array", items: { $ref: "#/components/schemas/MessagingPushDashboardStatus" } },
      recentFailures: { type: "array", items: { $ref: "#/components/schemas/MessagingPushDelivery" } },
    },
  );
  const appDeviceRegister = object(
    [
      "applicationId",
      "environment",
      "deviceKey",
      "platform",
      "deviceType",
      "provider",
      "token",
    ],
    {
      applicationId: id,
      environment: { type: "string", enum: ["development", "test", "production"] },
      deviceKey: { type: "string", minLength: 1, maxLength: 192 },
      platform: { type: "string", minLength: 1, maxLength: 32 },
      deviceType: { type: "string", minLength: 1, maxLength: 32 },
      provider: { type: "string", minLength: 2, maxLength: 32 },
      token: { type: "string", minLength: 1, maxLength: 8192, writeOnly: true, "x-sensitive": true },
      packageName: { type: "string", maxLength: 256 },
      locale: { type: "string", maxLength: 32 },
      timezone: { type: "string", maxLength: 64 },
      appVersion: { type: "string", maxLength: 64 },
      osVersion: { type: "string", maxLength: 96 },
      enabled: { type: "boolean" },
      optIn: { type: "boolean" },
      topics: { type: "array", maxItems: 20, items: { type: "string", maxLength: 64 } },
      metadata: jsonObject,
    },
  );
  return {
    MessagingPushPageInfo: pushPageInfo,
    MessagingPushCredentialField: credentialField,
    MessagingPushProviderCatalogItem: providerCatalogItem,
    MessagingPushProviderCatalogListResponse: pushEnvelope(
      "MessagingPushProviderCatalogListResponse",
      "MessagingPushProviderCatalogItem",
    ),
    MessagingPushApplication: application,
    MessagingPushApplicationCreateRequest: object(["name"], {
      name: { type: "string", minLength: 1, maxLength: 128 },
      description: { type: "string", maxLength: 512 },
    }),
    MessagingPushApplicationUpdateRequest: object([], {
      name: { type: "string", minLength: 1, maxLength: 128 },
      description: { type: "string", maxLength: 512 },
      enabled: { type: "boolean" },
      expectedVersion: int64,
    }),
    MessagingPushApplicationResponse: pushItemResponse("MessagingPushApplicationResponse", "MessagingPushApplication"),
    MessagingPushApplicationListResponse: pushEnvelope(
      "MessagingPushApplicationListResponse",
      "MessagingPushApplication",
    ),
    MessagingPushEnvironment: environment,
    MessagingPushEnvironmentUpdateRequest: object([], {
      enabled: { type: "boolean" },
      monthlyMessageQuota: { ...int64, description: "Monthly accepted-message quota; 0 means unlimited." },
      rateLimitPerMinute: { ...int64, description: "Per-minute send rate limit; 0 means unlimited." },
      messageRetentionDays: { ...int64, description: "Terminal message history retention in days; 0 means unlimited." },
      expectedVersion: int64,
    }),
    MessagingPushEnvironmentResponse: pushItemResponse("MessagingPushEnvironmentResponse", "MessagingPushEnvironment"),
    MessagingPushEnvironmentListResponse: pushEnvelope(
      "MessagingPushEnvironmentListResponse",
      "MessagingPushEnvironment",
    ),
    MessagingPushCredential: credential,
    MessagingPushCredentialCreateRequest: object(["name"], {
      name: { type: "string", minLength: 1, maxLength: 128 },
      scopes: { type: "array", maxItems: 16, items: { type: "string", maxLength: 64 } },
    }),
    MessagingPushCredentialResponse: pushItemResponse("MessagingPushCredentialResponse", "MessagingPushCredential"),
    MessagingPushCredentialListResponse: pushEnvelope(
      "MessagingPushCredentialListResponse",
      "MessagingPushCredential",
    ),
    MessagingPushProviderAccount: providerAccount,
    MessagingPushProviderAccountCreateRequest: object(["provider", "name", "secret"], {
      provider: { type: "string", minLength: 2, maxLength: 32 },
      name: { type: "string", minLength: 1, maxLength: 128 },
      config: jsonObject,
      secret: { type: "object", additionalProperties: true, writeOnly: true, "x-sensitive": true },
      enabled: { type: "boolean" },
      isDefault: { type: "boolean" },
    }),
    MessagingPushProviderAccountUpdateRequest: object(["name", "enabled", "isDefault", "expectedVersion"], {
      name: { type: "string", minLength: 1, maxLength: 128 },
      config: jsonObject,
      secret: { type: "object", additionalProperties: true, writeOnly: true, "x-sensitive": true },
      enabled: { type: "boolean" },
      isDefault: { type: "boolean" },
      expectedVersion: int64,
    }),
    MessagingPushProviderAccountResponse: pushItemResponse(
      "MessagingPushProviderAccountResponse",
      "MessagingPushProviderAccount",
    ),
    MessagingPushProviderAccountListResponse: pushEnvelope(
      "MessagingPushProviderAccountListResponse",
      "MessagingPushProviderAccount",
    ),
    MessagingPushEndpoint: endpoint,
    MessagingPushEndpointRegisterRequest: object(
      ["externalUserId", "deviceKey", "platform", "deviceType", "provider", "token"],
      {
        endpointId: id,
        externalUserId: { type: "string", minLength: 1, maxLength: 128 },
        deviceKey: { type: "string", minLength: 1, maxLength: 192 },
        platform: { type: "string", minLength: 1, maxLength: 32 },
        deviceType: { type: "string", minLength: 1, maxLength: 32 },
        provider: { type: "string", minLength: 2, maxLength: 32 },
        token: { type: "string", minLength: 1, maxLength: 8192, writeOnly: true, "x-sensitive": true },
        packageName: { type: "string", maxLength: 256 },
        locale: { type: "string", maxLength: 32 },
        timezone: { type: "string", maxLength: 64 },
        appVersion: { type: "string", maxLength: 64 },
        osVersion: { type: "string", maxLength: 96 },
        enabled: { type: "boolean" },
        optIn: { type: "boolean" },
        topics: { type: "array", maxItems: 20, items: { type: "string", maxLength: 64 } },
        metadata: jsonObject,
      },
    ),
    MessagingPushEndpointUpdateRequest: object([], {
      token: { type: "string", minLength: 1, maxLength: 8192, writeOnly: true, "x-sensitive": true },
      enabled: { type: "boolean" },
      optIn: { type: "boolean" },
      topics: { type: "array", maxItems: 20, items: { type: "string", maxLength: 64 } },
      locale: { type: "string", maxLength: 32 },
      timezone: { type: "string", maxLength: 64 },
      appVersion: { type: "string", maxLength: 64 },
      osVersion: { type: "string", maxLength: 96 },
    }),
    MessagingPushEndpointResponse: pushItemResponse("MessagingPushEndpointResponse", "MessagingPushEndpoint"),
    MessagingPushEndpointListResponse: pushEnvelope("MessagingPushEndpointListResponse", "MessagingPushEndpoint"),
    MessagingPushAppDeviceRegisterRequest: appDeviceRegister,
    MessagingPushAppDeviceUpdateRequest: object(["applicationId", "environment"], {
      applicationId: id,
      environment: { type: "string", enum: ["development", "test", "production"] },
      token: { type: "string", minLength: 1, maxLength: 8192, writeOnly: true, "x-sensitive": true },
      enabled: { type: "boolean" },
      optIn: { type: "boolean" },
      topics: { type: "array", maxItems: 20, items: { type: "string", maxLength: 64 } },
      locale: { type: "string", maxLength: 32 },
      timezone: { type: "string", maxLength: 64 },
      appVersion: { type: "string", maxLength: 64 },
      osVersion: { type: "string", maxLength: 96 },
    }),
    MessagingPushReceiptRequest: object(["applicationId", "environment", "messageId", "eventType"], {
      applicationId: id,
      environment: { type: "string", enum: ["development", "test", "production"] },
      deliveryId: id,
      messageId: id,
      endpointId: id,
      eventType: { type: "string", enum: ["delivered", "opened", "clicked"] },
    }),
    MessagingPushReceiptResult: object(["accepted", "resourceId", "status"], {
      accepted: { type: "boolean" },
      resourceId: id,
      status: { type: "string", enum: ["recorded"] },
    }),
    MessagingPushReceiptResponse: pushItemResponse("MessagingPushReceiptResponse", "MessagingPushReceiptResult"),
    MessagingPushTemplate: template,
    MessagingPushTemplateCreateRequest: object(["templateCode", "name"], {
      templateCode: { type: "string", minLength: 1, maxLength: 64 },
      name: { type: "string", minLength: 1, maxLength: 128 },
      titleTemplate: { type: "string", maxLength: 256 },
      bodyTemplate: { type: "string", maxLength: 4096 },
      defaultOptions: jsonObject,
      status: { type: "string", enum: ["draft", "active", "disabled"] },
    }),
    MessagingPushTemplateUpdateRequest: object(["name", "status", "expectedVersion"], {
      name: { type: "string", minLength: 1, maxLength: 128 },
      titleTemplate: { type: "string", maxLength: 256 },
      bodyTemplate: { type: "string", maxLength: 4096 },
      defaultOptions: jsonObject,
      status: { type: "string", enum: ["draft", "active", "disabled"] },
      expectedVersion: int64,
    }),
    MessagingPushTemplateResponse: pushItemResponse("MessagingPushTemplateResponse", "MessagingPushTemplate"),
    MessagingPushTemplateListResponse: pushEnvelope("MessagingPushTemplateListResponse", "MessagingPushTemplate"),
    MessagingPushOptions: pushOptions,
    MessagingPushTarget: target,
    MessagingPushMessage: message,
    MessagingPushMessageSendRequest: object(["target"], {
      templateCode: { type: "string", maxLength: 64 },
      variables: stringMap,
      title: { type: "string", maxLength: 256 },
      body: { type: "string", maxLength: 4096 },
      data: stringMap,
      target: { $ref: "#/components/schemas/MessagingPushTarget" },
      options: { $ref: "#/components/schemas/MessagingPushOptions" },
    }),
    MessagingPushMessageResponse: pushItemResponse("MessagingPushMessageResponse", "MessagingPushMessage"),
    MessagingPushMessageListResponse: pushEnvelope("MessagingPushMessageListResponse", "MessagingPushMessage"),
    MessagingPushDelivery: delivery,
    MessagingPushDeliveryListResponse: pushEnvelope("MessagingPushDeliveryListResponse", "MessagingPushDelivery"),
    MessagingPushDashboardBreakdown: dashboardBreakdown,
    MessagingPushDashboardStatus: dashboardStatus,
    MessagingPushDashboard: dashboard,
    MessagingPushDashboardResponse: pushItemResponse("MessagingPushDashboardResponse", "MessagingPushDashboard"),
    MessagingPushUsage: usage,
    MessagingPushUsageResponse: pushItemResponse("MessagingPushUsageResponse", "MessagingPushUsage"),
    MessagingPushUsageExportDaily: usageExportDaily,
    MessagingPushUsageExport: usageExport,
    MessagingPushUsageExportResponse: pushItemResponse("MessagingPushUsageExportResponse", "MessagingPushUsageExport"),
  };
}

function configurePushFamilies() {
  const app = FAMILIES.find((family) => family.family === "sdkwork-messaging-app-sdk");
  const backend = FAMILIES.find((family) => family.family === "sdkwork-messaging-backend-sdk");
  const optionalQuery = (name, schema) => queryParameter(name, schema);
  const optionalPage = (query) => [
    ...query,
    ...pageParameters(),
  ];
  app.routes.push(
    route(
      "GET",
      "/app/v3/api/messaging/push/devices",
      "pushDevices.my.list",
      "pushDevices",
      "messaging.push.devices.list",
      null,
      "MessagingPushEndpointListResponse",
      false,
      [
        queryParameter("application_id", { type: "string", minLength: 1, maxLength: 64 }),
        queryParameter("environment", { type: "string", enum: ["development", "test", "production"] }),
        ...pageParameters(),
      ],
    ),
    route(
      "POST",
      "/app/v3/api/messaging/push/devices",
      "pushDevices.my.register",
      "pushDevices",
      "messaging.push.devices.register",
      "MessagingPushAppDeviceRegisterRequest",
      "MessagingPushEndpointResponse",
      false,
    ),
    route(
      "PATCH",
      "/app/v3/api/messaging/push/devices/{deviceId}",
      "pushDevices.my.update",
      "pushDevices",
      "messaging.push.devices.update",
      "MessagingPushAppDeviceUpdateRequest",
      "MessagingPushEndpointResponse",
      false,
      [pathParameter("deviceId")],
    ),
    route(
      "DELETE",
      "/app/v3/api/messaging/push/devices/{deviceId}",
      "pushDevices.my.unregister",
      "pushDevices",
      "messaging.push.devices.unregister",
      null,
      null,
      false,
      [
        pathParameter("deviceId"),
        {
          name: "application_id",
          in: "query",
          required: true,
          schema: { type: "string", minLength: 1, maxLength: 64 },
        },
        {
          name: "environment",
          in: "query",
          required: true,
          schema: { type: "string", enum: ["development", "test", "production"] },
        },
      ],
    ),
    route(
      "POST",
      "/app/v3/api/messaging/push/receipts",
      "pushReceipts.create",
      "pushReceipts",
      "messaging.push.receipts.create",
      "MessagingPushReceiptRequest",
      "MessagingPushReceiptResponse",
      false,
    ),
  );

  const providerPath = "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/providers";
  const credentialPath = "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials";
  const messagePath = "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages";
  const templatePath = "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/templates";
  const devicePath = "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/devices";
  const appPath = "/backend/v3/api/messaging/push/applications";
  const envPath = "/backend/v3/api/messaging/push/applications/{applicationId}/environments";
  const scopeParams = [pathParameter("applicationId"), pathParameter("environment")];
  backend.routes.push(
    route("GET", "/backend/v3/api/messaging/push/providers", "pushCloud.providers.list", "pushCloudProviders", "messaging.push.providers.list", null, "MessagingPushProviderCatalogListResponse", false, [], null, false),
    route("GET", appPath, "pushCloud.applications.list", "pushCloudApplications", "messaging.push.applications.list", null, "MessagingPushApplicationListResponse", false, [optionalQuery("q", { type: "string", maxLength: 128 })]),
    route("POST", appPath, "pushCloud.applications.create", "pushCloudApplications", "messaging.push.applications.create", "MessagingPushApplicationCreateRequest", "MessagingPushApplicationResponse", false),
    route("GET", `${appPath}/{applicationId}`, "pushCloud.applications.retrieve", "pushCloudApplications", "messaging.push.applications.retrieve", null, "MessagingPushApplicationResponse", false, [pathParameter("applicationId")], null, false),
    route("PATCH", `${appPath}/{applicationId}`, "pushCloud.applications.update", "pushCloudApplications", "messaging.push.applications.update", "MessagingPushApplicationUpdateRequest", "MessagingPushApplicationResponse", false, [pathParameter("applicationId")]),
    route("GET", envPath, "pushCloud.environments.list", "pushCloudEnvironments", "messaging.push.environments.list", null, "MessagingPushEnvironmentListResponse", false, [pathParameter("applicationId")], null, false),
    route("PATCH", `${envPath}/{environment}`, "pushCloud.environments.update", "pushCloudEnvironments", "messaging.push.environments.update", "MessagingPushEnvironmentUpdateRequest", "MessagingPushEnvironmentResponse", false, [pathParameter("applicationId"), pathParameter("environment")]),
    route("GET", credentialPath, "pushCloud.credentials.list", "pushCloudCredentials", "messaging.push.credentials.list", null, "MessagingPushCredentialListResponse", false, scopeParams, null, false),
    route("POST", credentialPath, "pushCloud.credentials.create", "pushCloudCredentials", "messaging.push.credentials.create", "MessagingPushCredentialCreateRequest", "MessagingPushCredentialResponse", false, scopeParams),
    route("POST", `${credentialPath}/{credentialId}/revoke`, "pushCloud.credentials.revoke", "pushCloudCredentials", "messaging.push.credentials.revoke", null, "MessagingPushCredentialResponse", false, [...scopeParams, pathParameter("credentialId")]),
    route("POST", `${credentialPath}/{credentialId}/rotate`, "pushCloud.credentials.rotate", "pushCloudCredentials", "messaging.push.credentials.rotate", null, "MessagingPushCredentialResponse", false, [...scopeParams, pathParameter("credentialId")]),
    route("GET", providerPath, "pushCloud.providers.accounts.list", "pushCloudProviderAccounts", "messaging.push.providers.accounts.list", null, "MessagingPushProviderAccountListResponse", false, [...scopeParams, optionalQuery("provider", { type: "string", maxLength: 32 })], null, false),
    route("POST", providerPath, "pushCloud.providers.accounts.create", "pushCloudProviderAccounts", "messaging.push.providers.accounts.create", "MessagingPushProviderAccountCreateRequest", "MessagingPushProviderAccountResponse", false, scopeParams),
    route("PUT", `${providerPath}/{providerAccountId}`, "pushCloud.providers.accounts.update", "pushCloudProviderAccounts", "messaging.push.providers.accounts.update", "MessagingPushProviderAccountUpdateRequest", "MessagingPushProviderAccountResponse", false, [...scopeParams, pathParameter("providerAccountId")]),
    route("DELETE", `${providerPath}/{providerAccountId}`, "pushCloud.providers.accounts.delete", "pushCloudProviderAccounts", "messaging.push.providers.accounts.delete", null, null, false, [...scopeParams, pathParameter("providerAccountId")]),
    route("GET", messagePath, "pushCloud.messages.list", "pushCloudMessages", "messaging.push.messages.list", null, "MessagingPushMessageListResponse", false, [...scopeParams, optionalQuery("status", { type: "string" }), optionalQuery("target_type", { type: "string" })]),
    route("POST", messagePath, "pushCloud.messages.send", "pushCloudMessages", "messaging.push.messages.send", "MessagingPushMessageSendRequest", "MessagingPushMessageResponse", true, scopeParams),
    route("GET", `${messagePath}/{messageId}`, "pushCloud.messages.retrieve", "pushCloudMessages", "messaging.push.messages.retrieve", null, "MessagingPushMessageResponse", false, [...scopeParams, pathParameter("messageId")], null, false),
    route("POST", `${messagePath}/{messageId}/cancel`, "pushCloud.messages.cancel", "pushCloudMessages", "messaging.push.messages.cancel", null, "MessagingPushMessageResponse", false, [...scopeParams, pathParameter("messageId")]),
    route("GET", `${messagePath}/{messageId}/deliveries`, "pushCloud.messages.deliveries.list", "pushCloudDeliveries", "messaging.push.messages.deliveries.list", null, "MessagingPushDeliveryListResponse", false, [...scopeParams, pathParameter("messageId")]),
    route("GET", templatePath, "pushCloud.templates.list", "pushCloudTemplates", "messaging.push.templates.list", null, "MessagingPushTemplateListResponse", false, [...scopeParams, optionalQuery("q", { type: "string", maxLength: 128 })]),
    route("POST", templatePath, "pushCloud.templates.create", "pushCloudTemplates", "messaging.push.templates.create", "MessagingPushTemplateCreateRequest", "MessagingPushTemplateResponse", false, scopeParams),
    route("PUT", `${templatePath}/{templateId}`, "pushCloud.templates.update", "pushCloudTemplates", "messaging.push.templates.update", "MessagingPushTemplateUpdateRequest", "MessagingPushTemplateResponse", false, [...scopeParams, pathParameter("templateId")]),
    route("DELETE", `${templatePath}/{templateId}`, "pushCloud.templates.delete", "pushCloudTemplates", "messaging.push.templates.delete", null, null, false, [...scopeParams, pathParameter("templateId")]),
    route("GET", devicePath, "pushCloud.devices.list", "pushCloudDevices", "messaging.push.devices.list", null, "MessagingPushEndpointListResponse", false, [...scopeParams, optionalQuery("external_user_id", { type: "string" }), optionalQuery("platform", { type: "string" }), optionalQuery("provider", { type: "string" }), optionalQuery("status", { type: "string" })]),
    route("DELETE", `${devicePath}/{deviceId}`, "pushCloud.devices.delete", "pushCloudDevices", "messaging.push.devices.delete", null, null, false, [...scopeParams, pathParameter("deviceId")]),
    route("GET", `/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/stats`, "pushCloud.stats.retrieve", "pushCloudStats", "messaging.push.stats.retrieve", null, "MessagingPushDashboardResponse", false, [...scopeParams, optionalQuery("days", { type: "integer", minimum: 1, maximum: 365 })], null, false),
    route("GET", `/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/usage`, "pushCloud.usage.retrieve", "pushCloudUsage", "messaging.push.usage.retrieve", null, "MessagingPushUsageResponse", false, [...scopeParams, optionalQuery("period", { type: "string", pattern: "^[0-9]{4}-[0-9]{2}$" })], null, false),
    route("GET", `/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/usage/export`, "pushCloud.usage.export", "pushCloudUsage", "messaging.push.usage.retrieve", null, "MessagingPushUsageExportResponse", false, [...scopeParams, optionalQuery("period", { type: "string", pattern: "^[0-9]{4}-[0-9]{2}$" })], null, false),
  );

  const openPrefix = "/messaging/v3/api/push";
  const openScopeParams = [
    pathParameter("messageId"),
  ];
  FAMILIES.push({
    family: "sdkwork-messaging-sdk",
    title: "SDKWork Messaging Cloud Push Open API",
    description: "Server-to-server cloud push API authenticated by application server keys (X-API-Key): devices, templates, messages, deliveries, and usage.",
    apiAuthority: "sdkwork-messaging-open-api",
    surface: "open-api",
    sdkType: "custom",
    prefix: "/messaging/v3/api",
    domain: "messaging",
    tag: "push",
    packageName: "@sdkwork/messaging-sdk",
    routeCrate: "sdkwork-routes-messaging-push-open-api",
    auth: "api-key",
    routes: [
      route("GET", `${openPrefix}/messages`, "pushMessages.list", "pushMessages", "messaging.push.messages.list", null, "MessagingPushMessageListResponse", false, [optionalQuery("status", { type: "string" }), optionalQuery("target_type", { type: "string" })]),
      route("POST", `${openPrefix}/messages`, "pushMessages.send", "pushMessages", "messaging.push.messages.send", "MessagingPushMessageSendRequest", "MessagingPushMessageResponse", true),
      route("GET", `${openPrefix}/messages/{messageId}`, "pushMessages.retrieve", "pushMessages", "messaging.push.messages.retrieve", null, "MessagingPushMessageResponse", false, openScopeParams, null, false),
      route("GET", `${openPrefix}/messages/{messageId}/deliveries`, "pushMessages.deliveries.list", "pushMessages", "messaging.push.messages.deliveries.list", null, "MessagingPushDeliveryListResponse", false, openScopeParams),
      route("POST", `${openPrefix}/messages/{messageId}/cancel`, "pushMessages.cancel", "pushMessages", "messaging.push.messages.cancel", null, "MessagingPushMessageResponse", false, openScopeParams),
      route("GET", `${openPrefix}/devices`, "pushDevices.list", "pushDevices", "messaging.push.devices.list", null, "MessagingPushEndpointListResponse", false, [optionalQuery("external_user_id", { type: "string" }), optionalQuery("platform", { type: "string" }), optionalQuery("provider", { type: "string" }), optionalQuery("status", { type: "string" })]),
      route("POST", `${openPrefix}/devices`, "pushDevices.register", "pushDevices", "messaging.push.devices.register", "MessagingPushEndpointRegisterRequest", "MessagingPushEndpointResponse", false),
      route("GET", `${openPrefix}/devices/{deviceId}`, "pushDevices.retrieve", "pushDevices", "messaging.push.devices.retrieve", null, "MessagingPushEndpointResponse", false, [pathParameter("deviceId")], null, false),
      route("PATCH", `${openPrefix}/devices/{deviceId}`, "pushDevices.update", "pushDevices", "messaging.push.devices.update", "MessagingPushEndpointUpdateRequest", "MessagingPushEndpointResponse", false, [pathParameter("deviceId")]),
      route("DELETE", `${openPrefix}/devices/{deviceId}`, "pushDevices.unregister", "pushDevices", "messaging.push.devices.unregister", null, null, false, [pathParameter("deviceId")]),
      route("GET", `${openPrefix}/templates`, "pushTemplates.list", "pushTemplates", "messaging.push.templates.list", null, "MessagingPushTemplateListResponse", false, [optionalQuery("q", { type: "string", maxLength: 128 })]),
      route("POST", `${openPrefix}/templates`, "pushTemplates.create", "pushTemplates", "messaging.push.templates.create", "MessagingPushTemplateCreateRequest", "MessagingPushTemplateResponse", false),
      route("PUT", `${openPrefix}/templates/{templateId}`, "pushTemplates.update", "pushTemplates", "messaging.push.templates.update", "MessagingPushTemplateUpdateRequest", "MessagingPushTemplateResponse", false, [pathParameter("templateId")]),
      route("DELETE", `${openPrefix}/templates/{templateId}`, "pushTemplates.delete", "pushTemplates", "messaging.push.templates.delete", null, null, false, [pathParameter("templateId")]),
      route("GET", `${openPrefix}/usage`, "pushUsage.retrieve", "pushUsage", "messaging.push.usage.retrieve", null, "MessagingPushUsageResponse", false, [optionalQuery("period", { type: "string", pattern: "^[0-9]{4}-[0-9]{2}$" })], null, false),
      route("GET", `${openPrefix}/usage/export`, "pushUsage.export", "pushUsage", "messaging.push.usage.retrieve", null, "MessagingPushUsageExportResponse", false, [optionalQuery("period", { type: "string", pattern: "^[0-9]{4}-[0-9]{2}$" })], null, false),
    ],
  });
}

async function main() {
  configurePushFamilies();
  for (const family of FAMILIES) {
    const openApi = alignOpenApiOperationPatterns(bootstrapOpenApiEnvelope(buildOpenApi(family))).document;
    const alignedFamily = {
      ...family,
      routes: family.routes.map((route) => ({
        ...route,
        operationId: openApi.paths[route.path][route.method.toLowerCase()].operationId,
      })),
    };
    await writeJson(
      path.join(ROOT, "sdks", "_route-manifests", family.surface, `${family.routeCrate}.route-manifest.json`),
      routeManifest(alignedFamily),
    );
    await writeJson(path.join(ROOT, "sdks", family.family, "openapi", `${family.apiAuthority}.openapi.yaml`), openApi);
    await writeJson(
      path.join(ROOT, "sdks", family.family, "openapi", `${family.apiAuthority}.sdkgen.yaml`),
      {
        ...openApi,
        "x-sdkwork-derived-from": `openapi/${family.apiAuthority}.openapi.yaml`,
      },
    );
    await writeJson(path.join(ROOT, "sdks", family.family, "sdk-manifest.json"), await assembly(family));
    await writeJson(path.join(ROOT, "sdks", family.family, "specs", "component.spec.json"), component(family));
    await writeText(path.join(ROOT, "sdks", family.family, "bin", "generate-sdk.ps1"), generateSdkScript(family));
    await writeText(path.join(ROOT, "sdks", family.family, "README.md"), `# ${family.family}\n\n${family.description}\n`);
  }

  console.log(
    `Materialized sdkwork-messaging OpenAPI boundaries: ${FAMILIES.map((family) => `${family.family}: ${family.routes.length} routes`).join(", ")}`,
  );
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
