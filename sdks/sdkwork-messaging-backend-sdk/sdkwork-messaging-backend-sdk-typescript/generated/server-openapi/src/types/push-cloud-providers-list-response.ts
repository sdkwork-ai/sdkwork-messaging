import type { MessagingPushProviderCatalogItem } from './messaging-push-provider-catalog-item';
import type { PageInfo } from './page-info';

export interface PushCloudProvidersListResponse {
  code: 0;
  data: unknown & { items: MessagingPushProviderCatalogItem[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
