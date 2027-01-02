import type { MessagingPushApplication } from './messaging-push-application';
import type { PageInfo } from './page-info';

export interface PushCloudApplicationsListResponse {
  code: 0;
  data: unknown & { items: MessagingPushApplication[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
