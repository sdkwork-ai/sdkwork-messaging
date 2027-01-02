import type { MessagingPushCredential } from './messaging-push-credential';
import type { PageInfo } from './page-info';

export interface PushCloudCredentialsListResponse {
  code: 0;
  data: unknown & { items: MessagingPushCredential[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
