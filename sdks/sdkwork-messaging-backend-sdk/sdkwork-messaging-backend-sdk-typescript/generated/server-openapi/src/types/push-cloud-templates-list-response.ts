import type { MessagingPushTemplate } from './messaging-push-template';
import type { PageInfo } from './page-info';

export interface PushCloudTemplatesListResponse {
  code: 0;
  data: unknown & { items: MessagingPushTemplate[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
