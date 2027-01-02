import { createClient as createMessagingAppClient, type SdkworkAppClient } from "@sdkwork/messaging-app-sdk";
import type { AuthTokenManager } from "@sdkwork/sdk-common";

export interface MessagingPcSdkClients {
  messaging: SdkworkAppClient;
}

export function createMessagingPcSdkClients(
  appApiBaseUrl: string,
  tokenManager: AuthTokenManager,
): MessagingPcSdkClients {
  const messaging = createMessagingAppClient({
    baseUrl: appApiBaseUrl,
    tokenManager,
  });
  messaging.setTokenManager(tokenManager);
  return { messaging };
}


// Admin notify surface types are re-exported from the messaging backend SDK
// through this core package so feature packages never import generated SDK
// modules directly (verify-repo SDK ownership rule).
export type {
  SdkworkBackendClient as MessagingBackendSdkClient,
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
  MessagingOutboundMessage,
  MessagingOutboundMessageSendRequest,
  MessagingProviderInitializeResponse,
  MessagingPushApplication,
  MessagingPushApplicationCreateRequest,
  MessagingPushApplicationResponse,
  MessagingPushCredential,
  MessagingPushCredentialCreateRequest,
  MessagingPushDashboard,
  MessagingPushDashboardResponse,
  MessagingPushEnvironment,
  MessagingPushEnvironmentResponse,
  MessagingPushEndpoint,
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
  MessagingPushUsageResponse,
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
} from "@sdkwork/messaging-backend-sdk";
