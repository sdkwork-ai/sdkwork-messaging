import type { MessagingPushEnvironment } from './messaging-push-environment';
import type { MessagingPushPageInfo } from './messaging-push-page-info';

export interface MessagingPushEnvironmentListResponse {
  items: MessagingPushEnvironment[];
  pageInfo: MessagingPushPageInfo;
}
