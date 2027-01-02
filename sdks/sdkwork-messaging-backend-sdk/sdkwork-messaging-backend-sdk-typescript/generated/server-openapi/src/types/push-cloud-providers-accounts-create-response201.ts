import type { MessagingPushProviderAccountResponse } from './messaging-push-provider-account-response';

export interface PushCloudProvidersAccountsCreateResponse201 {
  code: 0;
  data: unknown & { item: MessagingPushProviderAccountResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
