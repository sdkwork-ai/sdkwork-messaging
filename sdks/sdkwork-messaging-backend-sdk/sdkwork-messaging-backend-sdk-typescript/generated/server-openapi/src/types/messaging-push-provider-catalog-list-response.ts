import type { MessagingPushPageInfo } from './messaging-push-page-info';
import type { MessagingPushProviderCatalogItem } from './messaging-push-provider-catalog-item';

export interface MessagingPushProviderCatalogListResponse {
  items: MessagingPushProviderCatalogItem[];
  pageInfo: MessagingPushPageInfo;
}
