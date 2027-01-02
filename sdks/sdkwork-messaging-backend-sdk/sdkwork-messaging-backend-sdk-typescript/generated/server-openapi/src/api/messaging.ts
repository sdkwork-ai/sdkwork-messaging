import { backendApiPath } from './paths';
import type { ApiRequestOptions, HttpClient } from '../http/client';

import type { MessagingAnnouncement, MessagingAnnouncementPublishRequest, MessagingAnnouncementResponse, MessagingDashboardSummary, MessagingEmailAccount, MessagingEmailAccountCreateRequest, MessagingEmailAccountResponse, MessagingEmailAccountUpdateRequest, MessagingEmailSender, MessagingEmailSenderCreateRequest, MessagingEmailSenderResponse, MessagingEmailSenderUpdateRequest, MessagingEmailSendRule, MessagingEmailSendRuleResponse, MessagingEmailSendRuleUpdateRequest, MessagingNotification, MessagingNotificationCreateRequest, MessagingNotificationResponse, MessagingOutboundMessage, MessagingOutboundMessageResponse, MessagingOutboundMessageSendRequest, MessagingProviderInitializeResponse, MessagingPushApplication, MessagingPushApplicationCreateRequest, MessagingPushApplicationResponse, MessagingPushApplicationUpdateRequest, MessagingPushCredential, MessagingPushCredentialCreateRequest, MessagingPushCredentialResponse, MessagingPushDashboardResponse, MessagingPushDelivery, MessagingPushEndpoint, MessagingPushEnvironment, MessagingPushEnvironmentResponse, MessagingPushEnvironmentUpdateRequest, MessagingPushMessage, MessagingPushMessageResponse, MessagingPushMessageSendRequest, MessagingPushProviderAccount, MessagingPushProviderAccountCreateRequest, MessagingPushProviderAccountResponse, MessagingPushProviderAccountUpdateRequest, MessagingPushProviderCatalogItem, MessagingPushTemplate, MessagingPushTemplateCreateRequest, MessagingPushTemplateResponse, MessagingPushTemplateUpdateRequest, MessagingPushUsageExportResponse, MessagingPushUsageResponse, MessagingSendRecord, MessagingSmsAccount, MessagingSmsAccountCreateRequest, MessagingSmsAccountResponse, MessagingSmsAccountUpdateRequest, MessagingSmsSendRule, MessagingSmsSendRuleResponse, MessagingSmsSendRuleUpdateRequest, MessagingSmsSignature, MessagingSmsSignatureCreateRequest, MessagingSmsSignatureResponse, MessagingSmsSignatureUpdateRequest, MessagingTemplate, MessagingTemplateCreateRequest, MessagingTemplateProviderBinding, MessagingTemplateProviderResponse, MessagingTemplateProviderSyncRequest, MessagingTemplateProviderSyncResponse, MessagingTemplateProviderUpdateRequest, MessagingTemplateResponse, MessagingTemplateUpdateRequest, MessagingVerificationPolicy, MessagingVerificationPolicyResponse, MessagingVerificationPolicyUpdateRequest, PageInfo } from '../types';


export interface MessagingPushCloudUsageRetrieveParams {
  period?: string;
}

export interface MessagingPushCloudUsageListParams {
  period?: string;
}

export class MessagingPushCloudUsageApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** pushCloud.usage.retrieve */
  async retrieve(applicationId: string, environment: string, params?: MessagingPushCloudUsageRetrieveParams, requestOptions?: ApiRequestOptions): Promise<MessagingPushUsageResponse> {
    const query = buildQueryString([
      { name: 'period', value: params?.period, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<MessagingPushUsageResponse>(appendQueryString(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/usage`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** pushCloud.usage.export */
  async list(applicationId: string, environment: string, params?: MessagingPushCloudUsageListParams, requestOptions?: ApiRequestOptions): Promise<MessagingPushUsageExportResponse> {
    const query = buildQueryString([
      { name: 'period', value: params?.period, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<MessagingPushUsageExportResponse>(appendQueryString(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/usage/export`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingPushCloudStatsRetrieveParams {
  days?: number;
}

export class MessagingPushCloudStatsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** pushCloud.stats.retrieve */
  async retrieve(applicationId: string, environment: string, params?: MessagingPushCloudStatsRetrieveParams, requestOptions?: ApiRequestOptions): Promise<MessagingPushDashboardResponse> {
    const query = buildQueryString([
      { name: 'days', value: params?.days, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<MessagingPushDashboardResponse>(appendQueryString(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/stats`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingPushCloudDevicesListParams {
  externalUserId?: string;
  platform?: string;
  provider?: string;
  status?: string;
  page?: number;
  pageSize?: number;
}

export class MessagingPushCloudDevicesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** pushCloud.devices.list */
  async list(applicationId: string, environment: string, params?: MessagingPushCloudDevicesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingPushEndpoint[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'external_user_id', value: params?.externalUserId, style: 'form', explode: true, allowReserved: false },
      { name: 'platform', value: params?.platform, style: 'form', explode: true, allowReserved: false },
      { name: 'provider', value: params?.provider, style: 'form', explode: true, allowReserved: false },
      { name: 'status', value: params?.status, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingPushEndpoint[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/devices`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** pushCloud.devices.delete */
  async delete(applicationId: string, environment: string, deviceId: string, requestOptions?: ApiRequestOptions): Promise<void> {
    return this.client.request<void>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/devices/${serializePathParameter(deviceId, { name: 'deviceId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any });
  }
}

export interface MessagingPushCloudTemplatesListParams {
  q?: string;
  page?: number;
  pageSize?: number;
}

export class MessagingPushCloudTemplatesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** pushCloud.templates.list */
  async list(applicationId: string, environment: string, params?: MessagingPushCloudTemplatesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingPushTemplate[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'q', value: params?.q, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingPushTemplate[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/templates`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** pushCloud.templates.create */
  async create(applicationId: string, environment: string, body: MessagingPushTemplateCreateRequest, requestOptions?: ApiRequestOptions): Promise<MessagingPushTemplateResponse> {
    return this.client.request<MessagingPushTemplateResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/templates`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** pushCloud.templates.update */
  async update(applicationId: string, environment: string, templateId: string, body: MessagingPushTemplateUpdateRequest, requestOptions?: ApiRequestOptions): Promise<MessagingPushTemplateResponse> {
    return this.client.request<MessagingPushTemplateResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/templates/${serializePathParameter(templateId, { name: 'templateId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** pushCloud.templates.delete */
  async delete(applicationId: string, environment: string, templateId: string, requestOptions?: ApiRequestOptions): Promise<void> {
    return this.client.request<void>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/templates/${serializePathParameter(templateId, { name: 'templateId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any });
  }
}

export interface MessagingPushCloudMessagesDeliveriesListParams {
  page?: number;
  pageSize?: number;
}

export class MessagingPushCloudMessagesDeliveriesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** pushCloud.messages.deliveries.list */
  async list(applicationId: string, environment: string, messageId: string, params?: MessagingPushCloudMessagesDeliveriesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingPushDelivery[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingPushDelivery[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/messages/${serializePathParameter(messageId, { name: 'messageId', style: 'simple', explode: false })}/deliveries`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }
}

export interface MessagingPushCloudMessagesListParams {
  status?: string;
  targetType?: string;
  page?: number;
  pageSize?: number;
}

export interface MessagingPushCloudMessagesCreateParams {
  idempotencyKey: string;
}

export class MessagingPushCloudMessagesApi {
  private client: HttpClient;
  public readonly deliveries: MessagingPushCloudMessagesDeliveriesApi;

  constructor(client: HttpClient) {
    this.client = client;
    this.deliveries = new MessagingPushCloudMessagesDeliveriesApi(client);
  }


/** pushCloud.messages.list */
  async list(applicationId: string, environment: string, params?: MessagingPushCloudMessagesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingPushMessage[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'status', value: params?.status, style: 'form', explode: true, allowReserved: false },
      { name: 'target_type', value: params?.targetType, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingPushMessage[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/messages`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** pushCloud.messages.send */
  async create(applicationId: string, environment: string, body: MessagingPushMessageSendRequest, params: MessagingPushCloudMessagesCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingPushMessageResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingPushMessageResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/messages`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** pushCloud.messages.retrieve */
  async retrieve(applicationId: string, environment: string, messageId: string, requestOptions?: ApiRequestOptions): Promise<MessagingPushMessageResponse> {
    return this.client.request<MessagingPushMessageResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/messages/${serializePathParameter(messageId, { name: 'messageId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** pushCloud.messages.cancel */
  async cancel(applicationId: string, environment: string, messageId: string, requestOptions?: ApiRequestOptions): Promise<MessagingPushMessageResponse> {
    return this.client.request<MessagingPushMessageResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/messages/${serializePathParameter(messageId, { name: 'messageId', style: 'simple', explode: false })}/cancel`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'item' });
  }
}

export class MessagingPushCloudCredentialsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** pushCloud.credentials.list */
  async list(applicationId: string, environment: string, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingPushCredential[]; pageInfo: PageInfo; }> {
    return this.client.request<{ items: MessagingPushCredential[]; pageInfo: PageInfo; }>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/credentials`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** pushCloud.credentials.create */
  async create(applicationId: string, environment: string, body: MessagingPushCredentialCreateRequest, requestOptions?: ApiRequestOptions): Promise<MessagingPushCredentialResponse> {
    return this.client.request<MessagingPushCredentialResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/credentials`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** pushCloud.credentials.revoke */
  async revoke(applicationId: string, environment: string, credentialId: string, requestOptions?: ApiRequestOptions): Promise<MessagingPushCredentialResponse> {
    return this.client.request<MessagingPushCredentialResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/credentials/${serializePathParameter(credentialId, { name: 'credentialId', style: 'simple', explode: false })}/revoke`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'item' });
  }

/** pushCloud.credentials.rotate */
  async rotate(applicationId: string, environment: string, credentialId: string, requestOptions?: ApiRequestOptions): Promise<MessagingPushCredentialResponse> {
    return this.client.request<MessagingPushCredentialResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/credentials/${serializePathParameter(credentialId, { name: 'credentialId', style: 'simple', explode: false })}/rotate`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'item' });
  }
}

export class MessagingPushCloudEnvironmentsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** pushCloud.environments.list */
  async list(applicationId: string, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingPushEnvironment[]; pageInfo: PageInfo; }> {
    return this.client.request<{ items: MessagingPushEnvironment[]; pageInfo: PageInfo; }>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** pushCloud.environments.update */
  async update(applicationId: string, environment: string, body: MessagingPushEnvironmentUpdateRequest, requestOptions?: ApiRequestOptions): Promise<MessagingPushEnvironmentResponse> {
    return this.client.request<MessagingPushEnvironmentResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingPushCloudApplicationsListParams {
  q?: string;
  page?: number;
  pageSize?: number;
}

export class MessagingPushCloudApplicationsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** pushCloud.applications.list */
  async list(params?: MessagingPushCloudApplicationsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingPushApplication[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'q', value: params?.q, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingPushApplication[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/push/applications`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** pushCloud.applications.create */
  async create(body: MessagingPushApplicationCreateRequest, requestOptions?: ApiRequestOptions): Promise<MessagingPushApplicationResponse> {
    return this.client.request<MessagingPushApplicationResponse>(backendApiPath(`/messaging/push/applications`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** pushCloud.applications.retrieve */
  async retrieve(applicationId: string, requestOptions?: ApiRequestOptions): Promise<MessagingPushApplicationResponse> {
    return this.client.request<MessagingPushApplicationResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** pushCloud.applications.update */
  async update(applicationId: string, body: MessagingPushApplicationUpdateRequest, requestOptions?: ApiRequestOptions): Promise<MessagingPushApplicationResponse> {
    return this.client.request<MessagingPushApplicationResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingPushCloudProvidersAccountsListParams {
  provider?: string;
}

export class MessagingPushCloudProvidersAccountsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** pushCloud.providers.accounts.list */
  async list(applicationId: string, environment: string, params?: MessagingPushCloudProvidersAccountsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingPushProviderAccount[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'provider', value: params?.provider, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingPushProviderAccount[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/providers`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** pushCloud.providers.accounts.create */
  async create(applicationId: string, environment: string, body: MessagingPushProviderAccountCreateRequest, requestOptions?: ApiRequestOptions): Promise<MessagingPushProviderAccountResponse> {
    return this.client.request<MessagingPushProviderAccountResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/providers`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** pushCloud.providers.accounts.update */
  async update(applicationId: string, environment: string, providerAccountId: string, body: MessagingPushProviderAccountUpdateRequest, requestOptions?: ApiRequestOptions): Promise<MessagingPushProviderAccountResponse> {
    return this.client.request<MessagingPushProviderAccountResponse>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/providers/${serializePathParameter(providerAccountId, { name: 'providerAccountId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** pushCloud.providers.accounts.delete */
  async delete(applicationId: string, environment: string, providerAccountId: string, requestOptions?: ApiRequestOptions): Promise<void> {
    return this.client.request<void>(backendApiPath(`/messaging/push/applications/${serializePathParameter(applicationId, { name: 'applicationId', style: 'simple', explode: false })}/environments/${serializePathParameter(environment, { name: 'environment', style: 'simple', explode: false })}/providers/${serializePathParameter(providerAccountId, { name: 'providerAccountId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any });
  }
}

export class MessagingPushCloudProvidersApi {
  private client: HttpClient;
  public readonly accounts: MessagingPushCloudProvidersAccountsApi;

  constructor(client: HttpClient) {
    this.client = client;
    this.accounts = new MessagingPushCloudProvidersAccountsApi(client);
  }


/** pushCloud.providers.list */
  async list(requestOptions?: ApiRequestOptions): Promise<{ items: MessagingPushProviderCatalogItem[]; pageInfo: PageInfo; }> {
    return this.client.request<{ items: MessagingPushProviderCatalogItem[]; pageInfo: PageInfo; }>(backendApiPath(`/messaging/push/providers`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }
}

export class MessagingPushCloudApi {
  public readonly providers: MessagingPushCloudProvidersApi;
  public readonly applications: MessagingPushCloudApplicationsApi;
  public readonly environments: MessagingPushCloudEnvironmentsApi;
  public readonly credentials: MessagingPushCloudCredentialsApi;
  public readonly messages: MessagingPushCloudMessagesApi;
  public readonly templates: MessagingPushCloudTemplatesApi;
  public readonly devices: MessagingPushCloudDevicesApi;
  public readonly stats: MessagingPushCloudStatsApi;
  public readonly usage: MessagingPushCloudUsageApi;

  constructor(client: HttpClient) {
    this.providers = new MessagingPushCloudProvidersApi(client);
    this.applications = new MessagingPushCloudApplicationsApi(client);
    this.environments = new MessagingPushCloudEnvironmentsApi(client);
    this.credentials = new MessagingPushCloudCredentialsApi(client);
    this.messages = new MessagingPushCloudMessagesApi(client);
    this.templates = new MessagingPushCloudTemplatesApi(client);
    this.devices = new MessagingPushCloudDevicesApi(client);
    this.stats = new MessagingPushCloudStatsApi(client);
    this.usage = new MessagingPushCloudUsageApi(client);
  }

}

export interface MessagingTemplateProvidersSyncParams {
  idempotencyKey: string;
}

export interface MessagingTemplateProvidersUpdateParams {
  idempotencyKey: string;
}

export class MessagingTemplateProvidersApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.templateProviders.list */
  async list(templateId: string, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingTemplateProviderBinding[]; pageInfo: PageInfo; }> {
    return this.client.request<{ items: MessagingTemplateProviderBinding[]; pageInfo: PageInfo; }>(backendApiPath(`/messaging/templates/${serializePathParameter(templateId, { name: 'templateId', style: 'simple', explode: false })}/providers`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.templateProviders.sync */
  async sync(templateId: string, body: MessagingTemplateProviderSyncRequest, params: MessagingTemplateProvidersSyncParams, requestOptions?: ApiRequestOptions): Promise<MessagingTemplateProviderSyncResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingTemplateProviderSyncResponse>(backendApiPath(`/messaging/templates/${serializePathParameter(templateId, { name: 'templateId', style: 'simple', explode: false })}/providers/sync`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** messaging.templateProviders.update */
  async update(templateId: string, provider: string, body: MessagingTemplateProviderUpdateRequest, params: MessagingTemplateProvidersUpdateParams, requestOptions?: ApiRequestOptions): Promise<MessagingTemplateProviderResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingTemplateProviderResponse>(backendApiPath(`/messaging/templates/${serializePathParameter(templateId, { name: 'templateId', style: 'simple', explode: false })}/providers/${serializePathParameter(provider, { name: 'provider', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingTemplatesListParams {
  channel?: 'sms' | 'email';
  status?: 'draft' | 'active' | 'disabled';
  q?: string;
  page?: number;
  pageSize?: number;
}

export interface MessagingTemplatesCreateParams {
  idempotencyKey: string;
}

export interface MessagingTemplatesRetrieveParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingTemplatesUpdateParams {
  idempotencyKey: string;
}

export interface MessagingTemplatesDeleteParams {
  idempotencyKey: string;
}

export class MessagingTemplatesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.templates.list */
  async list(params?: MessagingTemplatesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingTemplate[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'channel', value: params?.channel, style: 'form', explode: true, allowReserved: false },
      { name: 'status', value: params?.status, style: 'form', explode: true, allowReserved: false },
      { name: 'q', value: params?.q, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingTemplate[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/templates`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.templates.create */
  async create(body: MessagingTemplateCreateRequest, params: MessagingTemplatesCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingTemplateResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingTemplateResponse>(backendApiPath(`/messaging/templates`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** messaging.templates.retrieve */
  async retrieve(templateId: string, params?: MessagingTemplatesRetrieveParams, requestOptions?: ApiRequestOptions): Promise<MessagingTemplateResponse> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<MessagingTemplateResponse>(appendQueryString(backendApiPath(`/messaging/templates/${serializePathParameter(templateId, { name: 'templateId', style: 'simple', explode: false })}`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** messaging.templates.update */
  async update(templateId: string, body: MessagingTemplateUpdateRequest, params: MessagingTemplatesUpdateParams, requestOptions?: ApiRequestOptions): Promise<MessagingTemplateResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingTemplateResponse>(backendApiPath(`/messaging/templates/${serializePathParameter(templateId, { name: 'templateId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** messaging.templates.delete */
  async delete(templateId: string, params: MessagingTemplatesDeleteParams, requestOptions?: ApiRequestOptions): Promise<void> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<void>(backendApiPath(`/messaging/templates/${serializePathParameter(templateId, { name: 'templateId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any, ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}) });
  }
}

export interface MessagingSmsSendRulesListParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingSmsSendRulesUpdateParams {
  idempotencyKey: string;
}

export class MessagingSmsSendRulesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.smsSendRules.list */
  async list(params?: MessagingSmsSendRulesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingSmsSendRule[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingSmsSendRule[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/sms/send_rules`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.smsSendRules.update */
  async update(scenario: 'default' | 'verification_code' | 'system_notification' | 'marketing', body: MessagingSmsSendRuleUpdateRequest, params: MessagingSmsSendRulesUpdateParams, requestOptions?: ApiRequestOptions): Promise<MessagingSmsSendRuleResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingSmsSendRuleResponse>(backendApiPath(`/messaging/sms/send_rules/${serializePathParameter(scenario, { name: 'scenario', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingSmsSignaturesListParams {
  accountId?: string;
  page?: number;
  pageSize?: number;
}

export interface MessagingSmsSignaturesCreateParams {
  idempotencyKey: string;
}

export interface MessagingSmsSignaturesRetrieveParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingSmsSignaturesUpdateParams {
  idempotencyKey: string;
}

export interface MessagingSmsSignaturesDeleteParams {
  idempotencyKey: string;
}

export class MessagingSmsSignaturesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.smsSignatures.list */
  async list(params?: MessagingSmsSignaturesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingSmsSignature[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'account_id', value: params?.accountId, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingSmsSignature[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/sms/signatures`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.smsSignatures.create */
  async create(body: MessagingSmsSignatureCreateRequest, params: MessagingSmsSignaturesCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingSmsSignatureResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingSmsSignatureResponse>(backendApiPath(`/messaging/sms/signatures`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** messaging.smsSignatures.retrieve */
  async retrieve(signatureId: string, params?: MessagingSmsSignaturesRetrieveParams, requestOptions?: ApiRequestOptions): Promise<MessagingSmsSignatureResponse> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<MessagingSmsSignatureResponse>(appendQueryString(backendApiPath(`/messaging/sms/signatures/${serializePathParameter(signatureId, { name: 'signatureId', style: 'simple', explode: false })}`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** messaging.smsSignatures.update */
  async update(signatureId: string, body: MessagingSmsSignatureUpdateRequest, params: MessagingSmsSignaturesUpdateParams, requestOptions?: ApiRequestOptions): Promise<MessagingSmsSignatureResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingSmsSignatureResponse>(backendApiPath(`/messaging/sms/signatures/${serializePathParameter(signatureId, { name: 'signatureId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** messaging.smsSignatures.delete */
  async delete(signatureId: string, params: MessagingSmsSignaturesDeleteParams, requestOptions?: ApiRequestOptions): Promise<void> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<void>(backendApiPath(`/messaging/sms/signatures/${serializePathParameter(signatureId, { name: 'signatureId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any, ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}) });
  }
}

export interface MessagingSmsProvidersInitializeParams {
  idempotencyKey: string;
}

export class MessagingSmsProvidersApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.smsProviders.initialize */
  async initialize(provider: string, params: MessagingSmsProvidersInitializeParams, requestOptions?: ApiRequestOptions): Promise<MessagingProviderInitializeResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingProviderInitializeResponse>(backendApiPath(`/messaging/sms/providers/${serializePathParameter(provider, { name: 'provider', style: 'simple', explode: false })}/initialize`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingSmsAccountsListParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingSmsAccountsCreateParams {
  idempotencyKey: string;
}

export interface MessagingSmsAccountsRetrieveParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingSmsAccountsUpdateParams {
  idempotencyKey: string;
}

export interface MessagingSmsAccountsDeleteParams {
  idempotencyKey: string;
}

export class MessagingSmsAccountsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.smsAccounts.list */
  async list(params?: MessagingSmsAccountsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingSmsAccount[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingSmsAccount[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/sms/accounts`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.smsAccounts.create */
  async create(body: MessagingSmsAccountCreateRequest, params: MessagingSmsAccountsCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingSmsAccountResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingSmsAccountResponse>(backendApiPath(`/messaging/sms/accounts`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** messaging.smsAccounts.retrieve */
  async retrieve(accountId: string, params?: MessagingSmsAccountsRetrieveParams, requestOptions?: ApiRequestOptions): Promise<MessagingSmsAccountResponse> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<MessagingSmsAccountResponse>(appendQueryString(backendApiPath(`/messaging/sms/accounts/${serializePathParameter(accountId, { name: 'accountId', style: 'simple', explode: false })}`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** messaging.smsAccounts.update */
  async update(accountId: string, body: MessagingSmsAccountUpdateRequest, params: MessagingSmsAccountsUpdateParams, requestOptions?: ApiRequestOptions): Promise<MessagingSmsAccountResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingSmsAccountResponse>(backendApiPath(`/messaging/sms/accounts/${serializePathParameter(accountId, { name: 'accountId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** messaging.smsAccounts.delete */
  async delete(accountId: string, params: MessagingSmsAccountsDeleteParams, requestOptions?: ApiRequestOptions): Promise<void> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<void>(backendApiPath(`/messaging/sms/accounts/${serializePathParameter(accountId, { name: 'accountId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any, ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}) });
  }
}

export interface MessagingEmailSendRulesListParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingEmailSendRulesUpdateParams {
  idempotencyKey: string;
}

export class MessagingEmailSendRulesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.emailSendRules.list */
  async list(params?: MessagingEmailSendRulesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingEmailSendRule[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingEmailSendRule[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/email/send_rules`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.emailSendRules.update */
  async update(scenario: 'default' | 'verification_code' | 'system_notification' | 'marketing', body: MessagingEmailSendRuleUpdateRequest, params: MessagingEmailSendRulesUpdateParams, requestOptions?: ApiRequestOptions): Promise<MessagingEmailSendRuleResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingEmailSendRuleResponse>(backendApiPath(`/messaging/email/send_rules/${serializePathParameter(scenario, { name: 'scenario', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingEmailSendersListParams {
  accountId?: string;
  page?: number;
  pageSize?: number;
}

export interface MessagingEmailSendersCreateParams {
  idempotencyKey: string;
}

export interface MessagingEmailSendersRetrieveParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingEmailSendersUpdateParams {
  idempotencyKey: string;
}

export interface MessagingEmailSendersDeleteParams {
  idempotencyKey: string;
}

export class MessagingEmailSendersApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.emailSenders.list */
  async list(params?: MessagingEmailSendersListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingEmailSender[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'account_id', value: params?.accountId, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingEmailSender[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/email/senders`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.emailSenders.create */
  async create(body: MessagingEmailSenderCreateRequest, params: MessagingEmailSendersCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingEmailSenderResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingEmailSenderResponse>(backendApiPath(`/messaging/email/senders`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** messaging.emailSenders.retrieve */
  async retrieve(senderId: string, params?: MessagingEmailSendersRetrieveParams, requestOptions?: ApiRequestOptions): Promise<MessagingEmailSenderResponse> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<MessagingEmailSenderResponse>(appendQueryString(backendApiPath(`/messaging/email/senders/${serializePathParameter(senderId, { name: 'senderId', style: 'simple', explode: false })}`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** messaging.emailSenders.update */
  async update(senderId: string, body: MessagingEmailSenderUpdateRequest, params: MessagingEmailSendersUpdateParams, requestOptions?: ApiRequestOptions): Promise<MessagingEmailSenderResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingEmailSenderResponse>(backendApiPath(`/messaging/email/senders/${serializePathParameter(senderId, { name: 'senderId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** messaging.emailSenders.delete */
  async delete(senderId: string, params: MessagingEmailSendersDeleteParams, requestOptions?: ApiRequestOptions): Promise<void> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<void>(backendApiPath(`/messaging/email/senders/${serializePathParameter(senderId, { name: 'senderId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any, ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}) });
  }
}

export interface MessagingEmailProvidersInitializeParams {
  idempotencyKey: string;
}

export class MessagingEmailProvidersApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.emailProviders.initialize */
  async initialize(provider: string, params: MessagingEmailProvidersInitializeParams, requestOptions?: ApiRequestOptions): Promise<MessagingProviderInitializeResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingProviderInitializeResponse>(backendApiPath(`/messaging/email/providers/${serializePathParameter(provider, { name: 'provider', style: 'simple', explode: false })}/initialize`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingEmailAccountsListParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingEmailAccountsCreateParams {
  idempotencyKey: string;
}

export interface MessagingEmailAccountsRetrieveParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingEmailAccountsUpdateParams {
  idempotencyKey: string;
}

export interface MessagingEmailAccountsDeleteParams {
  idempotencyKey: string;
}

export class MessagingEmailAccountsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.emailAccounts.list */
  async list(params?: MessagingEmailAccountsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingEmailAccount[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingEmailAccount[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/email/accounts`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.emailAccounts.create */
  async create(body: MessagingEmailAccountCreateRequest, params: MessagingEmailAccountsCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingEmailAccountResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingEmailAccountResponse>(backendApiPath(`/messaging/email/accounts`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** messaging.emailAccounts.retrieve */
  async retrieve(accountId: string, params?: MessagingEmailAccountsRetrieveParams, requestOptions?: ApiRequestOptions): Promise<MessagingEmailAccountResponse> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<MessagingEmailAccountResponse>(appendQueryString(backendApiPath(`/messaging/email/accounts/${serializePathParameter(accountId, { name: 'accountId', style: 'simple', explode: false })}`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** messaging.emailAccounts.update */
  async update(accountId: string, body: MessagingEmailAccountUpdateRequest, params: MessagingEmailAccountsUpdateParams, requestOptions?: ApiRequestOptions): Promise<MessagingEmailAccountResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingEmailAccountResponse>(backendApiPath(`/messaging/email/accounts/${serializePathParameter(accountId, { name: 'accountId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }

/** messaging.emailAccounts.delete */
  async delete(accountId: string, params: MessagingEmailAccountsDeleteParams, requestOptions?: ApiRequestOptions): Promise<void> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<void>(backendApiPath(`/messaging/email/accounts/${serializePathParameter(accountId, { name: 'accountId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any, ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}) });
  }
}

export interface MessagingVerificationPoliciesListParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingVerificationPoliciesUpdateParams {
  idempotencyKey: string;
}

export class MessagingVerificationPoliciesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.verificationPolicies.list */
  async list(params?: MessagingVerificationPoliciesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingVerificationPolicy[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingVerificationPolicy[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/verification_policies`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.verificationPolicies.update */
  async update(policyId: string, body: MessagingVerificationPolicyUpdateRequest, params: MessagingVerificationPoliciesUpdateParams, requestOptions?: ApiRequestOptions): Promise<MessagingVerificationPolicyResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingVerificationPolicyResponse>(backendApiPath(`/messaging/verification_policies/${serializePathParameter(policyId, { name: 'policyId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingDashboardRetrieveParams {
  range?: number;
}

export class MessagingDashboardApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.dashboard.retrieve */
  async retrieve(params?: MessagingDashboardRetrieveParams, requestOptions?: ApiRequestOptions): Promise<MessagingDashboardSummary> {
    const query = buildQueryString([
      { name: 'range', value: params?.range, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<MessagingDashboardSummary>(appendQueryString(backendApiPath(`/messaging/dashboard`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingSmsSendRecordsListParams {
  status?: 'accepted' | 'queued' | 'sent' | 'delivered' | 'failed' | 'opened' | 'cancelled' | 'expired';
  q?: string;
  from_?: string;
  to?: string;
  page?: number;
  pageSize?: number;
}

export interface MessagingSmsSendRecordsCreateParams {
  idempotencyKey: string;
}

export class MessagingSmsSendRecordsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.smsSendRecords.list */
  async list(params?: MessagingSmsSendRecordsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingSendRecord[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'status', value: params?.status, style: 'form', explode: true, allowReserved: false },
      { name: 'q', value: params?.q, style: 'form', explode: true, allowReserved: false },
      { name: 'from', value: params?.from_, style: 'form', explode: true, allowReserved: false },
      { name: 'to', value: params?.to, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingSendRecord[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/sms/send_records`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.smsSendRecords.retrieve */
  async retrieve(recordId: string, requestOptions?: ApiRequestOptions): Promise<MessagingSendRecord> {
    return this.client.request<MessagingSendRecord>(backendApiPath(`/messaging/sms/send_records/${serializePathParameter(recordId, { name: 'recordId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** messaging.smsSendRecords.redispatch */
  async create(recordId: string, params: MessagingSmsSendRecordsCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingOutboundMessageResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingOutboundMessageResponse>(backendApiPath(`/messaging/sms/send_records/${serializePathParameter(recordId, { name: 'recordId', style: 'simple', explode: false })}/resend`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingEmailSendRecordsListParams {
  status?: 'accepted' | 'queued' | 'sent' | 'delivered' | 'failed' | 'opened' | 'cancelled' | 'expired';
  q?: string;
  from_?: string;
  to?: string;
  page?: number;
  pageSize?: number;
}

export interface MessagingEmailSendRecordsCreateParams {
  idempotencyKey: string;
}

export class MessagingEmailSendRecordsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.emailSendRecords.list */
  async list(params?: MessagingEmailSendRecordsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingSendRecord[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'status', value: params?.status, style: 'form', explode: true, allowReserved: false },
      { name: 'q', value: params?.q, style: 'form', explode: true, allowReserved: false },
      { name: 'from', value: params?.from_, style: 'form', explode: true, allowReserved: false },
      { name: 'to', value: params?.to, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingSendRecord[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/email/send_records`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.emailSendRecords.retrieve */
  async retrieve(recordId: string, requestOptions?: ApiRequestOptions): Promise<MessagingSendRecord> {
    return this.client.request<MessagingSendRecord>(backendApiPath(`/messaging/email/send_records/${serializePathParameter(recordId, { name: 'recordId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** messaging.emailSendRecords.redispatch */
  async create(recordId: string, params: MessagingEmailSendRecordsCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingOutboundMessageResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingOutboundMessageResponse>(backendApiPath(`/messaging/email/send_records/${serializePathParameter(recordId, { name: 'recordId', style: 'simple', explode: false })}/resend`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingOutboundMessagesListParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingOutboundMessagesCreateParams {
  idempotencyKey: string;
}

export class MessagingOutboundMessagesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.outboundMessages.list */
  async list(params?: MessagingOutboundMessagesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingOutboundMessage[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingOutboundMessage[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/outbound_messages`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.outboundMessages.send */
  async create(body: MessagingOutboundMessageSendRequest, params: MessagingOutboundMessagesCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingOutboundMessageResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingOutboundMessageResponse>(backendApiPath(`/messaging/outbound_messages`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingPushMessagesListParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingPushMessagesCreateParams {
  idempotencyKey: string;
}

export class MessagingPushMessagesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.pushMessages.list */
  async list(params?: MessagingPushMessagesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingPushMessage[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingPushMessage[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/push_messages`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.pushMessages.send */
  async create(body: MessagingPushMessageSendRequest, params: MessagingPushMessagesCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingPushMessageResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingPushMessageResponse>(backendApiPath(`/messaging/push_messages`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingAnnouncementsListParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingAnnouncementsCreateParams {
  idempotencyKey: string;
}

export class MessagingAnnouncementsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.announcements.list */
  async list(params?: MessagingAnnouncementsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingAnnouncement[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingAnnouncement[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/announcements`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.announcements.publish */
  async create(body: MessagingAnnouncementPublishRequest, params: MessagingAnnouncementsCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingAnnouncementResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingAnnouncementResponse>(backendApiPath(`/messaging/announcements`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export interface MessagingNotificationsListParams {
  page?: number;
  pageSize?: number;
}

export interface MessagingNotificationsCreateParams {
  idempotencyKey: string;
}

export class MessagingNotificationsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** messaging.notifications.list */
  async list(params?: MessagingNotificationsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: MessagingNotification[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: MessagingNotification[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/messaging/notifications`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** messaging.notifications.create */
  async create(body: MessagingNotificationCreateRequest, params: MessagingNotificationsCreateParams, requestOptions?: ApiRequestOptions): Promise<MessagingNotificationResponse> {
    const requestHeaders = buildRequestHeaders(
      {
        'Idempotency-Key': { value: params.idempotencyKey, style: 'simple', explode: false },
      },
      {}
    );
    return this.client.request<MessagingNotificationResponse>(backendApiPath(`/messaging/notifications`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', ...(requestHeaders !== undefined ? { headers: requestHeaders } : {}), sdkworkUnwrapKind: 'item' });
  }
}

export class MessagingApi {
  public readonly notifications: MessagingNotificationsApi;
  public readonly announcements: MessagingAnnouncementsApi;
  public readonly pushMessages: MessagingPushMessagesApi;
  public readonly outboundMessages: MessagingOutboundMessagesApi;
  public readonly emailSendRecords: MessagingEmailSendRecordsApi;
  public readonly smsSendRecords: MessagingSmsSendRecordsApi;
  public readonly dashboard: MessagingDashboardApi;
  public readonly verificationPolicies: MessagingVerificationPoliciesApi;
  public readonly emailAccounts: MessagingEmailAccountsApi;
  public readonly emailProviders: MessagingEmailProvidersApi;
  public readonly emailSenders: MessagingEmailSendersApi;
  public readonly emailSendRules: MessagingEmailSendRulesApi;
  public readonly smsAccounts: MessagingSmsAccountsApi;
  public readonly smsProviders: MessagingSmsProvidersApi;
  public readonly smsSignatures: MessagingSmsSignaturesApi;
  public readonly smsSendRules: MessagingSmsSendRulesApi;
  public readonly templates: MessagingTemplatesApi;
  public readonly templateProviders: MessagingTemplateProvidersApi;
  public readonly pushCloud: MessagingPushCloudApi;

  constructor(client: HttpClient) {
    this.notifications = new MessagingNotificationsApi(client);
    this.announcements = new MessagingAnnouncementsApi(client);
    this.pushMessages = new MessagingPushMessagesApi(client);
    this.outboundMessages = new MessagingOutboundMessagesApi(client);
    this.emailSendRecords = new MessagingEmailSendRecordsApi(client);
    this.smsSendRecords = new MessagingSmsSendRecordsApi(client);
    this.dashboard = new MessagingDashboardApi(client);
    this.verificationPolicies = new MessagingVerificationPoliciesApi(client);
    this.emailAccounts = new MessagingEmailAccountsApi(client);
    this.emailProviders = new MessagingEmailProvidersApi(client);
    this.emailSenders = new MessagingEmailSendersApi(client);
    this.emailSendRules = new MessagingEmailSendRulesApi(client);
    this.smsAccounts = new MessagingSmsAccountsApi(client);
    this.smsProviders = new MessagingSmsProvidersApi(client);
    this.smsSignatures = new MessagingSmsSignaturesApi(client);
    this.smsSendRules = new MessagingSmsSendRulesApi(client);
    this.templates = new MessagingTemplatesApi(client);
    this.templateProviders = new MessagingTemplateProvidersApi(client);
    this.pushCloud = new MessagingPushCloudApi(client);
  }

}

export function createMessagingApi(client: HttpClient): MessagingApi {
  return new MessagingApi(client);
}

function appendQueryString(path: string, rawQueryString: string): string {
  const query = rawQueryString.replace(/^\?+/, '');
  if (!query) {
    return path;
  }
  return path.includes('?') ? `${path}&${query}` : `${path}?${query}`;
}

interface PathParameterSpec {
  name: string;
  style: string;
  explode: boolean;
}

function serializePathParameter(value: unknown, spec: PathParameterSpec): string {
  if (value === undefined || value === null) {
    return '';
  }

  const style = spec.style || 'simple';
  if (Array.isArray(value)) {
    return serializePathArray(spec.name, value, style, spec.explode);
  }
  if (typeof value === 'object') {
    return serializePathObject(spec.name, value as Record<string, unknown>, style, spec.explode);
  }
  return pathPrefix(spec.name, style, false) + encodePathValue(serializePathPrimitive(value));
}

function serializePathArray(name: string, values: unknown[], style: string, explode: boolean): string {
  const serialized = values
    .filter((item) => item !== undefined && item !== null)
    .map((item) => encodePathValue(serializePathPrimitive(item)));
  if (serialized.length === 0) {
    return pathPrefix(name, style, false);
  }
  if (style === 'matrix') {
    return explode
      ? serialized.map((item) => `;${name}=${item}`).join('')
      : `;${name}=${serialized.join(',')}`;
  }
  return pathPrefix(name, style, false) + serialized.join(explode ? '.' : ',');
}

function serializePathObject(name: string, value: Record<string, unknown>, style: string, explode: boolean): string {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return pathPrefix(name, style, true);
  }
  if (style === 'matrix') {
    return explode
      ? entries.map(([key, entryValue]) => `;${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join('')
      : `;${name}=${entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',')}`;
  }
  const serialized = explode
    ? entries.map(([key, entryValue]) => `${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join(style === 'label' ? '.' : ',')
    : entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',');
  return pathPrefix(name, style, true) + serialized;
}

function pathPrefix(name: string, style: string, _objectValue: boolean): string {
  if (style === 'label') return '.';
  if (style === 'matrix') return `;${name}`;
  return '';
}

function encodePathValue(value: string): string {
  return encodeURIComponent(value);
}

function serializePathPrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}
interface QueryParameterSpec {
  name: string;
  value: unknown;
  style: string;
  explode: boolean;
  allowReserved: boolean;
  contentType?: string;
}

function buildQueryString(parameters: QueryParameterSpec[]): string {
  const pairs: string[] = [];
  for (const parameter of parameters) {
    appendSerializedParameter(pairs, parameter);
  }
  return pairs.join('&');
}

function appendSerializedParameter(pairs: string[], parameter: QueryParameterSpec): void {
  if (parameter.value === undefined || parameter.value === null) {
    return;
  }

  if (parameter.contentType) {
    pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(JSON.stringify(parameter.value), parameter.allowReserved)}`);
    return;
  }

  const style = parameter.style || 'form';
  if (style === 'deepObject') {
    appendDeepObjectParameter(pairs, parameter.name, parameter.value, parameter.allowReserved);
    return;
  }

  if (Array.isArray(parameter.value)) {
    appendArrayParameter(pairs, parameter.name, parameter.value, style, parameter.explode, parameter.allowReserved);
    return;
  }

  if (typeof parameter.value === 'object') {
    appendObjectParameter(pairs, parameter.name, parameter.value as Record<string, unknown>, style, parameter.explode, parameter.allowReserved);
    return;
  }

  pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(serializePrimitive(parameter.value), parameter.allowReserved)}`);
}

function appendArrayParameter(
  pairs: string[],
  name: string,
  value: unknown[],
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const values = value
    .filter((item) => item !== undefined && item !== null)
    .map((item) => serializePrimitive(item));
  if (values.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const item of values) {
      pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(item, allowReserved)}`);
    }
    return;
  }

  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(values.join(','), allowReserved)}`);
}

function appendObjectParameter(
  pairs: string[],
  name: string,
  value: Record<string, unknown>,
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const [key, entryValue] of entries) {
      pairs.push(`${encodeQueryComponent(key)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
    }
    return;
  }

  const serialized = entries.flatMap(([key, entryValue]) => [key, serializePrimitive(entryValue)]).join(',');
  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serialized, allowReserved)}`);
}

function appendDeepObjectParameter(
  pairs: string[],
  name: string,
  value: unknown,
  allowReserved: boolean,
): void {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serializePrimitive(value), allowReserved)}`);
    return;
  }

  for (const [key, entryValue] of Object.entries(value as Record<string, unknown>)) {
    if (entryValue === undefined || entryValue === null) {
      continue;
    }
    pairs.push(`${encodeQueryComponent(`${name}[${key}]`)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
  }
}

function serializePrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}

function encodeQueryComponent(value: string): string {
  return encodeURIComponent(value);
}

function encodeQueryValue(value: string, allowReserved: boolean): string {
  const encoded = encodeURIComponent(value);
  if (!allowReserved) {
    return encoded;
  }
  return encoded.replace(/%3A/gi, ':')
    .replace(/%2F/gi, '/')
    .replace(/%3F/gi, '?')
    .replace(/%23/gi, '#')
    .replace(/%5B/gi, '[')
    .replace(/%5D/gi, ']')
    .replace(/%40/gi, '@')
    .replace(/%21/gi, '!')
    .replace(/%24/gi, '$')
    .replace(/%26/gi, '&')
    .replace(/%27/gi, "'")
    .replace(/%28/gi, '(')
    .replace(/%29/gi, ')')
    .replace(/%2A/gi, '*')
    .replace(/%2B/gi, '+')
    .replace(/%2C/gi, ',')
    .replace(/%3B/gi, ';')
    .replace(/%3D/gi, '=');
}
function buildRequestHeaders(
  headers: Record<string, HeaderParameterSpec | undefined>,
  cookies: Record<string, HeaderParameterSpec | undefined> = {},
): Record<string, string> | undefined {
  const requestHeaders: Record<string, string> = {};

  for (const [name, parameter] of Object.entries(headers)) {
    const serialized = serializeParameterValue(parameter);
    if (serialized !== undefined) {
      requestHeaders[name] = serialized;
    }
  }

  const cookieHeader = buildCookieHeader(cookies);
  if (cookieHeader) {
    requestHeaders.Cookie = requestHeaders.Cookie
      ? `${requestHeaders.Cookie}; ${cookieHeader}`
      : cookieHeader;
  }

  return Object.keys(requestHeaders).length > 0 ? requestHeaders : undefined;
}

interface HeaderParameterSpec {
  value: unknown;
  style: string;
  explode: boolean;
  contentType?: string;
}

function buildCookieHeader(cookies: Record<string, HeaderParameterSpec | undefined>): string | undefined {
  const pairs: string[] = [];
  for (const [name, parameter] of Object.entries(cookies)) {
    const serialized = serializeParameterValue(parameter);
    if (serialized !== undefined) {
      pairs.push(`${encodeURIComponent(name)}=${encodeURIComponent(serialized)}`);
    }
  }
  return pairs.length > 0 ? pairs.join('; ') : undefined;
}

function serializeParameterValue(parameter: HeaderParameterSpec | undefined): string | undefined {
  const value = parameter?.value;
  if (value === undefined || value === null) {
    return undefined;
  }
  if (parameter?.contentType) {
    return JSON.stringify(value);
  }
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (Array.isArray(value)) {
    return value.map((item) => serializeHeaderPrimitive(item)).join(',');
  }
  if (typeof value === 'object' && value !== null) {
    return serializeHeaderObject(value as Record<string, unknown>, parameter?.explode === true);
  }
  return serializeHeaderPrimitive(value);
}

function serializeHeaderObject(value: Record<string, unknown>, explode: boolean): string {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (explode) {
    return entries.map(([key, entryValue]) => `${key}=${serializeHeaderPrimitive(entryValue)}`).join(',');
  }
  return entries.flatMap(([key, entryValue]) => [key, serializeHeaderPrimitive(entryValue)]).join(',');
}

function serializeHeaderPrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  return String(value);
}
