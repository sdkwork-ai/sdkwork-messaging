import type { MessagingPushUsageResponse } from './messaging-push-usage-response';

export interface PushUsageRetrieveResponse {
  code: 0;
  data: unknown & { item: MessagingPushUsageResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
