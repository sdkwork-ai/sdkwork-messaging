import type { MessagingPushApplicationResponse } from './messaging-push-application-response';

export interface PushCloudApplicationsRetrieveResponse {
  code: 0;
  data: unknown & { item: MessagingPushApplicationResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
