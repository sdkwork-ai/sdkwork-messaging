import type { MessagingPushMessage } from './messaging-push-message';
import type { MessagingPushPageInfo } from './messaging-push-page-info';

export interface MessagingPushMessageListResponse {
  items: MessagingPushMessage[];
  pageInfo: MessagingPushPageInfo;
}
