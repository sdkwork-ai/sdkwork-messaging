import type { MessagingPushPageInfo } from './messaging-push-page-info';
import type { MessagingPushProviderAccount } from './messaging-push-provider-account';

export interface MessagingPushProviderAccountListResponse {
  items: MessagingPushProviderAccount[];
  pageInfo: MessagingPushPageInfo;
}
