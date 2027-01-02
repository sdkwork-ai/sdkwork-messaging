import type { MessagingPushEnvironment } from './messaging-push-environment';
import type { PageInfo } from './page-info';

export interface PushCloudEnvironmentsListResponse {
  code: 0;
  data: unknown & { items: MessagingPushEnvironment[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
