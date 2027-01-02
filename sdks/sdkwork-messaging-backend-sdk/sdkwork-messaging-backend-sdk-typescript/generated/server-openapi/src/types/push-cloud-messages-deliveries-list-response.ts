import type { MessagingPushDelivery } from './messaging-push-delivery';
import type { PageInfo } from './page-info';

export interface PushCloudMessagesDeliveriesListResponse {
  code: 0;
  data: unknown & { items: MessagingPushDelivery[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
