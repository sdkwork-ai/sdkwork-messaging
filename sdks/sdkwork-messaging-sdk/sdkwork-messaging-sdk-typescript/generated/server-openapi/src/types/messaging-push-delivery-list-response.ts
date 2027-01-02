import type { MessagingPushDelivery } from './messaging-push-delivery';
import type { MessagingPushPageInfo } from './messaging-push-page-info';

export interface MessagingPushDeliveryListResponse {
  items: MessagingPushDelivery[];
  pageInfo: MessagingPushPageInfo;
}
