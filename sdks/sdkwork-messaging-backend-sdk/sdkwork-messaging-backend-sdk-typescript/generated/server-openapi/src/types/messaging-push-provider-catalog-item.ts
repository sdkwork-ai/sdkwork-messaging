import type { MessagingPushCredentialField } from './messaging-push-credential-field';

export interface MessagingPushProviderCatalogItem {
  code: string;
  displayName: string;
  protocolFamily: string;
  apiOrigin: string;
  platforms: string[];
  deviceTypes: string[];
  supportsBatch: boolean;
  supportsTopics: boolean;
  supportsScheduled: boolean;
  supportsReceipts: boolean;
  credentialFields: MessagingPushCredentialField[];
}
