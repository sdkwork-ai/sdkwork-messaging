import type { MessagingPushTemplate } from './messaging-push-template';
import type { PageInfo } from './page-info';

export interface PushTemplatesListResponse {
  code: 0;
  data: unknown & { items: MessagingPushTemplate[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
