import type { MessagingPushEndpoint } from './messaging-push-endpoint';
import type { MessagingPushPageInfo } from './messaging-push-page-info';

export interface MessagingPushEndpointListResponse {
  items: MessagingPushEndpoint[];
  pageInfo: MessagingPushPageInfo;
}
