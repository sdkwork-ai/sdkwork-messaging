import type { MessagingPushProviderAccount } from './messaging-push-provider-account';
import type { PageInfo } from './page-info';

export interface PushCloudProvidersAccountsListResponse {
  code: 0;
  data: unknown & { items: MessagingPushProviderAccount[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
