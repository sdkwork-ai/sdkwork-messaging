import type { MessagingPushApplication } from './messaging-push-application';
import type { MessagingPushPageInfo } from './messaging-push-page-info';

export interface MessagingPushApplicationListResponse {
  items: MessagingPushApplication[];
  pageInfo: MessagingPushPageInfo;
}
