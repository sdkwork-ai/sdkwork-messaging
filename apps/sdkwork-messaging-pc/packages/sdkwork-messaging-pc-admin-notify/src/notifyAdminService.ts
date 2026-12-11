//! Messaging admin service: multi-provider channel configuration and message
//! templates through the injected `@sdkwork/messaging-backend-sdk` client.

import type {
  MessagingDashboardSummary,
  MessagingEmailAccount,
  MessagingEmailAccountCreateRequest,
  MessagingEmailAccountUpdateRequest,
  MessagingEmailSendRule,
  MessagingEmailSendRuleUpdateRequest,
  MessagingEmailSender,
  MessagingEmailSenderCreateRequest,
  MessagingEmailSenderUpdateRequest,
  MessagingOutboundMessage,
  MessagingOutboundMessageSendRequest,
  MessagingProviderInitializeResponse,
  MessagingSendRecord,
  MessagingSmsAccount,
  MessagingSmsAccountCreateRequest,
  MessagingSmsAccountUpdateRequest,
  MessagingSmsSendRule,
  MessagingSmsSendRuleUpdateRequest,
  MessagingSmsSignature,
  MessagingSmsSignatureCreateRequest,
  MessagingSmsSignatureUpdateRequest,
  MessagingTemplate,
  MessagingTemplateCreateRequest,
  MessagingTemplateProviderBinding,
  MessagingTemplateProviderSyncResult,
  MessagingTemplateProviderUpdateRequest,
  MessagingTemplateUpdateRequest,
} from "@sdkwork/messaging-pc-core";

import { messagingBackendSdkClient } from "./sdk-client";

/**
 * The generated client declares resource responses as `{ item }` but its
 * `sdkworkUnwrapKind: "item"` runtime already returns `data.item`. Keep the
 * runtime contract (the item itself) and cast away the stale envelope type.
 */
function unwrapSdkItem<T>(response: unknown): T {
  return response as T;
}

export type {
  MessagingDashboardSummary,
  MessagingEmailAccount,
  MessagingEmailAccountCreateRequest,
  MessagingEmailAccountUpdateRequest,
  MessagingEmailSendRule,
  MessagingEmailSendRuleStep,
  MessagingEmailSendRuleUpdateRequest,
  MessagingEmailSender,
  MessagingEmailSenderCreateRequest,
  MessagingEmailSenderUpdateRequest,
  MessagingProviderInitializeResponse,
  MessagingSendAttempt,
  MessagingSendRecord,
  MessagingSmsAccount,
  MessagingSmsAccountCreateRequest,
  MessagingSmsAccountUpdateRequest,
  MessagingSmsSendRule,
  MessagingSmsSendRuleStep,
  MessagingSmsSendRuleUpdateRequest,
  MessagingSmsSignature,
  MessagingSmsSignatureCreateRequest,
  MessagingSmsSignatureUpdateRequest,
  MessagingTemplate,
  MessagingTemplateCreateRequest,
  MessagingTemplateProviderBinding,
  MessagingTemplateProviderSyncResult,
  MessagingTemplateProviderUpdateRequest,
  MessagingTemplateUpdateRequest,
} from "@sdkwork/messaging-pc-core";

export type MessagingChannelType = "sms" | "email";

export type MessagingEmailProvider =
  | "smtp"
  | "enterprise_mail"
  // Enterprise-mailbox vendors (migration 0013).
  | "tencent_exmail"
  | "aliyun_mail"
  | "netease_qiye"
  | "mail_263"
  | "coremail"
  | "lark_mail"
  | "exchange_online"
  | "exchange_cn"
  | "sohu_mail"
  | "huawei_mail"
  | "sina_mail"
  | "google_workspace"
  | "aliyun"
  | "tencent"
  | "tencent_mail"
  | "mail_139"
  | "gmail"
  | "microsoft"
  | "sendgrid"
  | "mailgun"
  | "amazon_ses"
  | "postmark"
  | "resend";

export type MessagingSmsProvider =
  | "aliyun"
  | "tencent"
  | "huawei"
  | "yuntongxun"
  | "submail"
  | "chuanglan"
  | "twilio"
  | "generic_http";

export type MessagingEmailSendScenario =
  | "default"
  | "verification_code"
  | "system_notification"
  | "marketing";

export type MessagingTemplateStatus = "draft" | "active" | "disabled";

export type MessagingTemplateApprovalStatus = "not_applicable" | "pending" | "approved" | "rejected";

export interface MessagingTemplatePage {
  items: MessagingTemplate[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  hasMore: boolean;
}

export interface MessagingEmailAccountPage {
  items: MessagingEmailAccount[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  hasMore: boolean;
}

export interface MessagingEmailSenderPage {
  items: MessagingEmailSender[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  hasMore: boolean;
}

export interface MessagingSmsAccountPage {
  items: MessagingSmsAccount[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  hasMore: boolean;
}

export interface MessagingSmsSignaturePage {
  items: MessagingSmsSignature[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  hasMore: boolean;
}

export type MessagingSendRecordStatus =
  | "accepted"
  | "queued"
  | "sent"
  | "delivered"
  | "failed"
  | "opened"
  | "cancelled"
  | "expired";

export interface MessagingSendRecordFilters {
  status?: MessagingSendRecordStatus;
  q?: string;
  /** RFC3339 timestamp or `YYYY-MM-DD` date. */
  from?: string;
  /** RFC3339 timestamp or `YYYY-MM-DD` date (inclusive day when date-only). */
  to?: string;
}

export interface MessagingSendRecordPage {
  items: MessagingSendRecord[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  hasMore: boolean;
}

/**
 * True when the transport error is an optimistic-concurrency conflict
 * (HTTP 409 / problem code 40901, DATABASE_SPEC §17). Duck-typed on the
 * transport SDK's `SdkError` to keep this package free of a direct
 * dependency on `@sdkwork/sdk-common`.
 */
export function isConflictError(error: unknown): boolean {
  if (typeof error !== "object" || error === null) {
    return false;
  }
  const status = (error as { httpStatus?: unknown }).httpStatus;
  if (status === 409) {
    return true;
  }
  const problem = (error as { problem?: { code?: unknown } }).problem;
  return problem?.code === 40901;
}

function nextIdempotencyKey(): string {
  return `admin-${Date.now()}-${Math.random().toString(36).slice(2, 10)}`;
}

function toPage<T>(response: { items: T[]; pageInfo: { page?: number; pageSize?: number; totalItems?: unknown; totalPages?: number; hasMore?: boolean } }): {
  items: T[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  hasMore: boolean;
} {
  const pageInfo = response.pageInfo;
  return {
    items: response.items,
    page: pageInfo.page ?? 1,
    pageSize: pageInfo.pageSize ?? 20,
    totalItems: Number(pageInfo.totalItems ?? 0),
    totalPages: pageInfo.totalPages ?? 0,
    hasMore: pageInfo.hasMore ?? false,
  };
}

async function listEmailAccounts(params: {
  page?: number;
  pageSize?: number;
}): Promise<MessagingEmailAccountPage> {
  const response = await messagingBackendSdkClient().messaging.emailAccounts.list({
    page: params.page ?? 1,
    pageSize: params.pageSize ?? 50,
  });
  return toPage(response);
}

async function createEmailAccount(
  input: MessagingEmailAccountCreateRequest,
): Promise<MessagingEmailAccount> {
  const response = await messagingBackendSdkClient().messaging.emailAccounts.create(
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function updateEmailAccount(
  accountId: string,
  input: MessagingEmailAccountUpdateRequest,
): Promise<MessagingEmailAccount> {
  const response = await messagingBackendSdkClient().messaging.emailAccounts.update(
    accountId,
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function deleteEmailAccount(accountId: string): Promise<void> {
  await messagingBackendSdkClient().messaging.emailAccounts.delete(accountId, {
    idempotencyKey: nextIdempotencyKey(),
  });
}

/**
 * Idempotently initializes one email provider's default configuration:
 * account preset, sender identity, and scenario routing steps. Missing config
 * keys are merged; existing values and credentials are preserved.
 */
async function initializeEmailProvider(
  provider: MessagingEmailProvider,
): Promise<MessagingProviderInitializeResponse> {
  return await messagingBackendSdkClient().messaging.emailProviders.initialize(provider, {
    idempotencyKey: nextIdempotencyKey(),
  });
}

async function listEmailSenders(params: {
  accountId?: string;
  page?: number;
  pageSize?: number;
}): Promise<MessagingEmailSenderPage> {
  const response = await messagingBackendSdkClient().messaging.emailSenders.list({
    accountId: params.accountId,
    page: params.page ?? 1,
    pageSize: params.pageSize ?? 100,
  });
  return toPage(response);
}

async function createEmailSender(
  input: MessagingEmailSenderCreateRequest,
): Promise<MessagingEmailSender> {
  const response = await messagingBackendSdkClient().messaging.emailSenders.create(
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function updateEmailSender(
  senderId: string,
  input: MessagingEmailSenderUpdateRequest,
): Promise<MessagingEmailSender> {
  const response = await messagingBackendSdkClient().messaging.emailSenders.update(
    senderId,
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function deleteEmailSender(senderId: string): Promise<void> {
  await messagingBackendSdkClient().messaging.emailSenders.delete(senderId, {
    idempotencyKey: nextIdempotencyKey(),
  });
}

async function listEmailSendRules(): Promise<MessagingEmailSendRule[]> {
  const response = await messagingBackendSdkClient().messaging.emailSendRules.list();
  return response.items;
}

async function updateEmailSendRule(
  scenario: MessagingEmailSendScenario,
  input: MessagingEmailSendRuleUpdateRequest,
): Promise<MessagingEmailSendRule> {
  const response = await messagingBackendSdkClient().messaging.emailSendRules.update(
    scenario,
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function listSmsAccounts(params: {
  page?: number;
  pageSize?: number;
}): Promise<MessagingSmsAccountPage> {
  const response = await messagingBackendSdkClient().messaging.smsAccounts.list({
    page: params.page ?? 1,
    pageSize: params.pageSize ?? 50,
  });
  return toPage(response);
}

async function createSmsAccount(
  input: MessagingSmsAccountCreateRequest,
): Promise<MessagingSmsAccount> {
  const response = await messagingBackendSdkClient().messaging.smsAccounts.create(
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function updateSmsAccount(
  accountId: string,
  input: MessagingSmsAccountUpdateRequest,
): Promise<MessagingSmsAccount> {
  const response = await messagingBackendSdkClient().messaging.smsAccounts.update(
    accountId,
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function deleteSmsAccount(accountId: string): Promise<void> {
  await messagingBackendSdkClient().messaging.smsAccounts.delete(accountId, {
    idempotencyKey: nextIdempotencyKey(),
  });
}

/**
 * Idempotently initializes one SMS provider's default configuration: account
 * preset, signature identity, and scenario routing steps. Missing config keys
 * are merged; existing values and credentials are preserved.
 */
async function initializeSmsProvider(
  provider: MessagingSmsProvider,
): Promise<MessagingProviderInitializeResponse> {
  return await messagingBackendSdkClient().messaging.smsProviders.initialize(provider, {
    idempotencyKey: nextIdempotencyKey(),
  });
}

async function listSmsSignatures(params: {
  accountId?: string;
  page?: number;
  pageSize?: number;
}): Promise<MessagingSmsSignaturePage> {
  const response = await messagingBackendSdkClient().messaging.smsSignatures.list({
    accountId: params.accountId,
    page: params.page ?? 1,
    pageSize: params.pageSize ?? 100,
  });
  return toPage(response);
}

async function createSmsSignature(
  input: MessagingSmsSignatureCreateRequest,
): Promise<MessagingSmsSignature> {
  const response = await messagingBackendSdkClient().messaging.smsSignatures.create(
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function updateSmsSignature(
  signatureId: string,
  input: MessagingSmsSignatureUpdateRequest,
): Promise<MessagingSmsSignature> {
  const response = await messagingBackendSdkClient().messaging.smsSignatures.update(
    signatureId,
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function deleteSmsSignature(signatureId: string): Promise<void> {
  await messagingBackendSdkClient().messaging.smsSignatures.delete(signatureId, {
    idempotencyKey: nextIdempotencyKey(),
  });
}

/**
 * Enqueues one outbound message.
 *
 * The caller supplies the already-rendered `body`/`subject` (`{{variable}}`
 * tokens substituted) plus the `templateCode` they were rendered from; the
 * backend records the code alongside the message so a test send stays
 * traceable to its template in the send records.
 */
async function sendOutboundMessage(
  input: MessagingOutboundMessageSendRequest,
): Promise<MessagingOutboundMessage> {
  const response = await messagingBackendSdkClient().messaging.outboundMessages.create(
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function listSmsSendRules(): Promise<MessagingSmsSendRule[]> {
  const response = await messagingBackendSdkClient().messaging.smsSendRules.list();
  return response.items;
}

async function updateSmsSendRule(
  scenario: MessagingEmailSendScenario,
  input: MessagingSmsSendRuleUpdateRequest,
): Promise<MessagingSmsSendRule> {
  const response = await messagingBackendSdkClient().messaging.smsSendRules.update(
    scenario,
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

// -------------------------------------------------------------- send records

async function listEmailSendRecords(
  params: MessagingSendRecordFilters & { page?: number; pageSize?: number },
): Promise<MessagingSendRecordPage> {
  const response = await messagingBackendSdkClient().messaging.emailSendRecords.list({
    status: params.status,
    q: params.q,
    from_: params.from,
    to: params.to,
    page: params.page ?? 1,
    pageSize: params.pageSize ?? 20,
  });
  return toPage(response);
}

async function retrieveEmailSendRecord(recordId: string): Promise<MessagingSendRecord> {
  return messagingBackendSdkClient().messaging.emailSendRecords.retrieve(recordId);
}

async function listSmsSendRecords(
  params: MessagingSendRecordFilters & { page?: number; pageSize?: number },
): Promise<MessagingSendRecordPage> {
  const response = await messagingBackendSdkClient().messaging.smsSendRecords.list({
    status: params.status,
    q: params.q,
    from_: params.from,
    to: params.to,
    page: params.page ?? 1,
    pageSize: params.pageSize ?? 20,
  });
  return toPage(response);
}

async function retrieveSmsSendRecord(recordId: string): Promise<MessagingSendRecord> {
  return messagingBackendSdkClient().messaging.smsSendRecords.retrieve(recordId);
}

async function redispatchEmailSendRecord(
  recordId: string,
): Promise<MessagingOutboundMessage> {
  const response = await messagingBackendSdkClient().messaging.emailSendRecords.create(recordId, {
    idempotencyKey: nextIdempotencyKey(),
  });
  return response.item;
}

async function redispatchSmsSendRecord(
  recordId: string,
): Promise<MessagingOutboundMessage> {
  const response = await messagingBackendSdkClient().messaging.smsSendRecords.create(recordId, {
    idempotencyKey: nextIdempotencyKey(),
  });
  return response.item;
}

// ---------------------------------------------------------------- dashboard

async function getNotificationDashboard(rangeDays = 30): Promise<MessagingDashboardSummary> {
  return messagingBackendSdkClient().messaging.dashboard.retrieve({ range: rangeDays });
}

async function listTemplates(params: {
  channel?: MessagingChannelType;
  status?: MessagingTemplateStatus;
  q?: string;
  page?: number;
  pageSize?: number;
}): Promise<MessagingTemplatePage> {
  const response = await messagingBackendSdkClient().messaging.templates.list({
    channel: params.channel,
    status: params.status,
    q: params.q,
    page: params.page ?? 1,
    pageSize: params.pageSize ?? 20,
  });
  return toPage(response);
}

async function createTemplate(input: MessagingTemplateCreateRequest): Promise<MessagingTemplate> {
  const response = await messagingBackendSdkClient().messaging.templates.create(
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function retrieveTemplate(templateId: string): Promise<MessagingTemplate> {
  const response = await messagingBackendSdkClient().messaging.templates.retrieve(templateId);
  return unwrapSdkItem(response);
}

async function updateTemplate(
  templateId: string,
  input: MessagingTemplateUpdateRequest,
): Promise<MessagingTemplate> {
  const response = await messagingBackendSdkClient().messaging.templates.update(
    templateId,
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return unwrapSdkItem(response);
}

async function deleteTemplate(templateId: string): Promise<void> {
  await messagingBackendSdkClient().messaging.templates.delete(templateId, {
    idempotencyKey: nextIdempotencyKey(),
  });
}

async function listTemplateProviders(
  templateId: string,
): Promise<MessagingTemplateProviderBinding[]> {
  const response = await messagingBackendSdkClient().messaging.templateProviders.list(templateId);
  return response.items;
}

async function syncTemplateProviders(
  templateId: string,
  options: { providers?: string[]; overwrite?: boolean } = {},
): Promise<MessagingTemplateProviderSyncResult> {
  const response = await messagingBackendSdkClient().messaging.templateProviders.sync(
    templateId,
    {
      ...(options.providers ? { providers: options.providers } : {}),
      ...(options.overwrite !== undefined ? { overwrite: options.overwrite } : {}),
    },
    { idempotencyKey: nextIdempotencyKey() },
  );
  // The generated declaration still names the resource envelope, while the
  // SDK's `item` unwrap returns the sync result object at runtime.
  return response as unknown as MessagingTemplateProviderSyncResult;
}

async function updateTemplateProvider(
  templateId: string,
  provider: string,
  input: MessagingTemplateProviderUpdateRequest,
): Promise<MessagingTemplateProviderBinding> {
  const response = await messagingBackendSdkClient().messaging.templateProviders.update(
    templateId,
    provider,
    input,
    { idempotencyKey: nextIdempotencyKey() },
  );
  return response as unknown as MessagingTemplateProviderBinding;
}

export interface NotifyAdminService {
  listEmailAccounts(params: { page?: number; pageSize?: number }): Promise<MessagingEmailAccountPage>;
  createEmailAccount(input: MessagingEmailAccountCreateRequest): Promise<MessagingEmailAccount>;
  updateEmailAccount(
    accountId: string,
    input: MessagingEmailAccountUpdateRequest,
  ): Promise<MessagingEmailAccount>;
  deleteEmailAccount(accountId: string): Promise<void>;
  initializeEmailProvider(
    provider: MessagingEmailProvider,
  ): Promise<MessagingProviderInitializeResponse>;
  listEmailSenders(params: {
    accountId?: string;
    page?: number;
    pageSize?: number;
  }): Promise<MessagingEmailSenderPage>;
  createEmailSender(input: MessagingEmailSenderCreateRequest): Promise<MessagingEmailSender>;
  updateEmailSender(
    senderId: string,
    input: MessagingEmailSenderUpdateRequest,
  ): Promise<MessagingEmailSender>;
  deleteEmailSender(senderId: string): Promise<void>;
  listEmailSendRules(): Promise<MessagingEmailSendRule[]>;
  updateEmailSendRule(
    scenario: MessagingEmailSendScenario,
    input: MessagingEmailSendRuleUpdateRequest,
  ): Promise<MessagingEmailSendRule>;
  listSmsAccounts(params: { page?: number; pageSize?: number }): Promise<MessagingSmsAccountPage>;
  createSmsAccount(input: MessagingSmsAccountCreateRequest): Promise<MessagingSmsAccount>;
  updateSmsAccount(
    accountId: string,
    input: MessagingSmsAccountUpdateRequest,
  ): Promise<MessagingSmsAccount>;
  deleteSmsAccount(accountId: string): Promise<void>;
  initializeSmsProvider(
    provider: MessagingSmsProvider,
  ): Promise<MessagingProviderInitializeResponse>;
  listSmsSignatures(params: {
    accountId?: string;
    page?: number;
    pageSize?: number;
  }): Promise<MessagingSmsSignaturePage>;
  createSmsSignature(input: MessagingSmsSignatureCreateRequest): Promise<MessagingSmsSignature>;
  updateSmsSignature(
    signatureId: string,
    input: MessagingSmsSignatureUpdateRequest,
  ): Promise<MessagingSmsSignature>;
  deleteSmsSignature(signatureId: string): Promise<void>;
  /** Enqueues one outbound message (used by the template test-send dialog). */
  sendOutboundMessage(input: MessagingOutboundMessageSendRequest): Promise<MessagingOutboundMessage>;
  listSmsSendRules(): Promise<MessagingSmsSendRule[]>;
  updateSmsSendRule(
    scenario: MessagingEmailSendScenario,
    input: MessagingSmsSendRuleUpdateRequest,
  ): Promise<MessagingSmsSendRule>;
  listEmailSendRecords(
    params: MessagingSendRecordFilters & { page?: number; pageSize?: number },
  ): Promise<MessagingSendRecordPage>;
  retrieveEmailSendRecord(recordId: string): Promise<MessagingSendRecord>;
  redispatchEmailSendRecord?(recordId: string): Promise<MessagingOutboundMessage>;
  listSmsSendRecords(
    params: MessagingSendRecordFilters & { page?: number; pageSize?: number },
  ): Promise<MessagingSendRecordPage>;
  retrieveSmsSendRecord(recordId: string): Promise<MessagingSendRecord>;
  redispatchSmsSendRecord?(recordId: string): Promise<MessagingOutboundMessage>;
  getNotificationDashboard(rangeDays?: number): Promise<MessagingDashboardSummary>;
  listTemplates(params: {
    channel?: MessagingChannelType;
    status?: MessagingTemplateStatus;
    q?: string;
    page?: number;
    pageSize?: number;
  }): Promise<MessagingTemplatePage>;
  createTemplate(input: MessagingTemplateCreateRequest): Promise<MessagingTemplate>;
  retrieveTemplate(templateId: string): Promise<MessagingTemplate>;
  updateTemplate(
    templateId: string,
    input: MessagingTemplateUpdateRequest,
  ): Promise<MessagingTemplate>;
  deleteTemplate(templateId: string): Promise<void>;
  listTemplateProviders(templateId: string): Promise<MessagingTemplateProviderBinding[]>;
  syncTemplateProviders(
    templateId: string,
    options?: { providers?: string[]; overwrite?: boolean },
  ): Promise<MessagingTemplateProviderSyncResult>;
  updateTemplateProvider(
    templateId: string,
    provider: string,
    input: MessagingTemplateProviderUpdateRequest,
  ): Promise<MessagingTemplateProviderBinding>;
}

export function createNotifyAdminService(): NotifyAdminService {
  return {
    listEmailAccounts,
    createEmailAccount,
    updateEmailAccount,
    deleteEmailAccount,
    initializeEmailProvider,
    listEmailSenders,
    createEmailSender,
    updateEmailSender,
    deleteEmailSender,
    listEmailSendRules,
    updateEmailSendRule,
    listSmsAccounts,
    createSmsAccount,
    updateSmsAccount,
    deleteSmsAccount,
    initializeSmsProvider,
    listSmsSignatures,
    createSmsSignature,
    updateSmsSignature,
    deleteSmsSignature,
    sendOutboundMessage,
    listSmsSendRules,
    updateSmsSendRule,
    listEmailSendRecords,
    retrieveEmailSendRecord,
    redispatchEmailSendRecord,
    listSmsSendRecords,
    retrieveSmsSendRecord,
    redispatchSmsSendRecord,
    getNotificationDashboard,
    listTemplates,
    createTemplate,
    retrieveTemplate,
    updateTemplate,
    deleteTemplate,
    listTemplateProviders,
    syncTemplateProviders,
    updateTemplateProvider,
  };
}

/**
 * Process-wide default service instance for pages that are not given an
 * injected `service` prop. The underlying transport client is resolved through
 * the holder at call time, so this instance stays valid even when the host
 * configures the SDK client after module load; creating it per render would
 * change callback identities every render and retrigger page load effects.
 */
export const defaultNotifyAdminService: NotifyAdminService = createNotifyAdminService();

// Template variable extraction lives in the dependency-free presentation
// helpers so previews and tests share one implementation.
export { extractTemplateVariables } from "./templatePreview";

