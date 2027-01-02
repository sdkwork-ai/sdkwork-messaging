//! Cloud push console service backed by the injected backend SDK client.

import type {
  MessagingPushApplication,
  MessagingPushApplicationCreateRequest,
  MessagingPushCredential,
  MessagingPushCredentialCreateRequest,
  MessagingPushDashboard,
  MessagingPushEndpoint,
  MessagingPushEnvironment,
  MessagingPushEnvironmentUpdateRequest,
  MessagingPushMessage,
  MessagingPushMessageSendRequest,
  MessagingPushProviderAccount,
  MessagingPushProviderAccountCreateRequest,
  MessagingPushProviderAccountUpdateRequest,
  MessagingPushProviderCatalogItem,
  MessagingPushTemplate,
  MessagingPushTemplateCreateRequest,
  MessagingPushTemplateUpdateRequest,
  MessagingPushUsage,
} from "@sdkwork/messaging-pc-core";

import { messagingBackendSdkClient } from "./sdk-client";

function unwrapSdkItem<T>(response: unknown): T {
  return response as T;
}

export interface PushApplicationPage {
  items: MessagingPushApplication[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  hasMore: boolean;
}

export interface PushMessagePage {
  items: MessagingPushMessage[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  hasMore: boolean;
}

export type { MessagingPushProviderAccount };

function toPage<T>(response: {
  items: T[];
  pageInfo: {
    page?: number;
    pageSize?: number;
    totalItems?: unknown;
    totalPages?: number;
    hasMore?: boolean;
  };
}): {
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

async function listPushApplications(params: {
  q?: string;
  page?: number;
  pageSize?: number;
}): Promise<PushApplicationPage> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.applications.list({
    q: params.q,
    page: params.page,
    pageSize: params.pageSize,
  });
  return toPage(response as never);
}

async function listPushEnvironments(applicationId: string): Promise<MessagingPushEnvironment[]> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.environments.list(
    applicationId,
  );
  return (response as { items: MessagingPushEnvironment[] }).items;
}

async function getPushDashboard(
  applicationId: string,
  environment: string,
  days: number,
): Promise<MessagingPushDashboard> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.stats.retrieve(
    applicationId,
    environment,
    { days },
  );
  return unwrapSdkItem<MessagingPushDashboard>(response);
}

async function getPushUsage(
  applicationId: string,
  environment: string,
  period?: string,
): Promise<MessagingPushUsage> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.usage.retrieve(
    applicationId,
    environment,
    { period },
  );
  return unwrapSdkItem<MessagingPushUsage>(response);
}

async function updatePushEnvironment(
  applicationId: string,
  environment: string,
  input: MessagingPushEnvironmentUpdateRequest,
): Promise<MessagingPushEnvironment> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.environments.update(
    applicationId,
    environment,
    input,
  );
  return unwrapSdkItem<MessagingPushEnvironment>(response);
}

async function listPushProviderAccounts(
  applicationId: string,
  environment: string,
): Promise<MessagingPushProviderAccount[]> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.providers.accounts.list(
    applicationId,
    environment,
  );
  return (response as { items: MessagingPushProviderAccount[] }).items;
}

async function listPushMessages(
  applicationId: string,
  environment: string,
  params: { page?: number; pageSize?: number },
): Promise<PushMessagePage> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.messages.list(
    applicationId,
    environment,
    {
      page: params.page,
      pageSize: params.pageSize,
    },
  );
  return toPage(response as never);
}

async function createPushApplication(
  input: MessagingPushApplicationCreateRequest,
): Promise<MessagingPushApplication> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.applications.create(input);
  return unwrapSdkItem<MessagingPushApplication>(response);
}

async function listPushProviders(): Promise<MessagingPushProviderCatalogItem[]> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.providers.list();
  return (response as { items: MessagingPushProviderCatalogItem[] }).items;
}

async function createPushProviderAccount(
  applicationId: string,
  environment: string,
  input: MessagingPushProviderAccountCreateRequest,
): Promise<MessagingPushProviderAccount> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.providers.accounts.create(
    applicationId,
    environment,
    input,
  );
  return unwrapSdkItem<MessagingPushProviderAccount>(response);
}

async function sendPushMessage(
  applicationId: string,
  environment: string,
  input: MessagingPushMessageSendRequest,
  idempotencyKey: string,
): Promise<MessagingPushMessage> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.messages.create(
    applicationId,
    environment,
    input,
    { idempotencyKey },
  );
  return unwrapSdkItem<MessagingPushMessage>(response);
}

async function updatePushProviderAccount(
  applicationId: string,
  environment: string,
  providerAccountId: string,
  input: MessagingPushProviderAccountUpdateRequest,
): Promise<MessagingPushProviderAccount> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.providers.accounts.update(
    applicationId,
    environment,
    providerAccountId,
    input,
  );
  return unwrapSdkItem<MessagingPushProviderAccount>(response);
}

async function deletePushProviderAccount(
  applicationId: string,
  environment: string,
  providerAccountId: string,
): Promise<void> {
  await messagingBackendSdkClient().messaging.pushCloud.providers.accounts.delete(
    applicationId,
    environment,
    providerAccountId,
  );
}

async function listPushDevices(
  applicationId: string,
  environment: string,
): Promise<MessagingPushEndpoint[]> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.devices.list(
    applicationId,
    environment,
    { page: 1, pageSize: 50 },
  );
  return (response as { items: MessagingPushEndpoint[] }).items;
}

async function unregisterPushDevice(
  applicationId: string,
  environment: string,
  deviceId: string,
): Promise<void> {
  await messagingBackendSdkClient().messaging.pushCloud.devices.delete(
    applicationId,
    environment,
    deviceId,
  );
}

async function listPushTemplates(
  applicationId: string,
  environment: string,
): Promise<MessagingPushTemplate[]> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.templates.list(
    applicationId,
    environment,
    { page: 1, pageSize: 50 },
  );
  return (response as { items: MessagingPushTemplate[] }).items;
}

async function createPushTemplate(
  applicationId: string,
  environment: string,
  input: MessagingPushTemplateCreateRequest,
): Promise<MessagingPushTemplate> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.templates.create(
    applicationId,
    environment,
    input,
  );
  return unwrapSdkItem<MessagingPushTemplate>(response);
}

async function updatePushTemplate(
  applicationId: string,
  environment: string,
  templateId: string,
  input: MessagingPushTemplateUpdateRequest,
): Promise<MessagingPushTemplate> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.templates.update(
    applicationId,
    environment,
    templateId,
    input,
  );
  return unwrapSdkItem<MessagingPushTemplate>(response);
}

async function deletePushTemplate(
  applicationId: string,
  environment: string,
  templateId: string,
): Promise<void> {
  await messagingBackendSdkClient().messaging.pushCloud.templates.delete(
    applicationId,
    environment,
    templateId,
  );
}

async function listPushCredentials(
  applicationId: string,
  environment: string,
): Promise<MessagingPushCredential[]> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.credentials.list(
    applicationId,
    environment,
  );
  return (response as { items: MessagingPushCredential[] }).items;
}

async function createPushCredential(
  applicationId: string,
  environment: string,
  input: MessagingPushCredentialCreateRequest,
): Promise<MessagingPushCredential> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.credentials.create(
    applicationId,
    environment,
    input,
  );
  return unwrapSdkItem<MessagingPushCredential>(response);
}

async function revokePushCredential(
  applicationId: string,
  environment: string,
  credentialId: string,
): Promise<MessagingPushCredential> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.credentials.revoke(
    applicationId,
    environment,
    credentialId,
  );
  return unwrapSdkItem<MessagingPushCredential>(response);
}

async function rotatePushCredential(
  applicationId: string,
  environment: string,
  credentialId: string,
): Promise<MessagingPushCredential> {
  const response = await messagingBackendSdkClient().messaging.pushCloud.credentials.rotate(
    applicationId,
    environment,
    credentialId,
  );
  return unwrapSdkItem<MessagingPushCredential>(response);
}

export interface PushAdminService {
  listApplications(params: { q?: string; page?: number; pageSize?: number }): Promise<PushApplicationPage>;
  createApplication(input: MessagingPushApplicationCreateRequest): Promise<MessagingPushApplication>;
  listEnvironments(applicationId: string): Promise<MessagingPushEnvironment[]>;
  listCredentials(applicationId: string, environment: string): Promise<MessagingPushCredential[]>;
  createCredential(
    applicationId: string,
    environment: string,
    input: MessagingPushCredentialCreateRequest,
  ): Promise<MessagingPushCredential>;
  revokeCredential(
    applicationId: string,
    environment: string,
    credentialId: string,
  ): Promise<MessagingPushCredential>;
  rotateCredential(
    applicationId: string,
    environment: string,
    credentialId: string,
  ): Promise<MessagingPushCredential>;
  getDashboard(applicationId: string, environment: string, days: number): Promise<MessagingPushDashboard>;
  getUsage(applicationId: string, environment: string, period?: string): Promise<MessagingPushUsage>;
  updateEnvironment(
    applicationId: string,
    environment: string,
    input: MessagingPushEnvironmentUpdateRequest,
  ): Promise<MessagingPushEnvironment>;
  listProviders(): Promise<MessagingPushProviderCatalogItem[]>;
  listProviderAccounts(applicationId: string, environment: string): Promise<MessagingPushProviderAccount[]>;
  createProviderAccount(
    applicationId: string,
    environment: string,
    input: MessagingPushProviderAccountCreateRequest,
  ): Promise<MessagingPushProviderAccount>;
  updateProviderAccount(
    applicationId: string,
    environment: string,
    providerAccountId: string,
    input: MessagingPushProviderAccountUpdateRequest,
  ): Promise<MessagingPushProviderAccount>;
  deleteProviderAccount(
    applicationId: string,
    environment: string,
    providerAccountId: string,
  ): Promise<void>;
  listDevices(applicationId: string, environment: string): Promise<MessagingPushEndpoint[]>;
  unregisterDevice(applicationId: string, environment: string, deviceId: string): Promise<void>;
  listTemplates(applicationId: string, environment: string): Promise<MessagingPushTemplate[]>;
  createTemplate(
    applicationId: string,
    environment: string,
    input: MessagingPushTemplateCreateRequest,
  ): Promise<MessagingPushTemplate>;
  updateTemplate(
    applicationId: string,
    environment: string,
    templateId: string,
    input: MessagingPushTemplateUpdateRequest,
  ): Promise<MessagingPushTemplate>;
  deleteTemplate(applicationId: string, environment: string, templateId: string): Promise<void>;
  sendMessage(
    applicationId: string,
    environment: string,
    input: MessagingPushMessageSendRequest,
    idempotencyKey: string,
  ): Promise<MessagingPushMessage>;
  listMessages(
    applicationId: string,
    environment: string,
    params: { page?: number; pageSize?: number },
  ): Promise<PushMessagePage>;
}

export function createPushAdminService(): PushAdminService {
  return {
    listApplications: listPushApplications,
    createApplication: createPushApplication,
    listEnvironments: listPushEnvironments,
    listCredentials: listPushCredentials,
    createCredential: createPushCredential,
    revokeCredential: revokePushCredential,
    rotateCredential: rotatePushCredential,
    getDashboard: getPushDashboard,
    getUsage: getPushUsage,
    updateEnvironment: updatePushEnvironment,
    listProviders: listPushProviders,
    listProviderAccounts: listPushProviderAccounts,
    createProviderAccount: createPushProviderAccount,
    updateProviderAccount: updatePushProviderAccount,
    deleteProviderAccount: deletePushProviderAccount,
    listDevices: listPushDevices,
    unregisterDevice: unregisterPushDevice,
    listTemplates: listPushTemplates,
    createTemplate: createPushTemplate,
    updateTemplate: updatePushTemplate,
    deleteTemplate: deletePushTemplate,
    sendMessage: sendPushMessage,
    listMessages: listPushMessages,
  };
}

export const defaultPushAdminService: PushAdminService = createPushAdminService();
