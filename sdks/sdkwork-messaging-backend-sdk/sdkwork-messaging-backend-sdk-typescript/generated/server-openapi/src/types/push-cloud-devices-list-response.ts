import type { MessagingPushEndpoint } from './messaging-push-endpoint';
import type { PageInfo } from './page-info';

export interface PushCloudDevicesListResponse {
  code: 0;
  data: unknown & { items: MessagingPushEndpoint[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
