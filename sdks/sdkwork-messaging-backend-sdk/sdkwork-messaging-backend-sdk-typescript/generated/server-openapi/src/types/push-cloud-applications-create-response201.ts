import type { MessagingPushApplicationResponse } from './messaging-push-application-response';

export interface PushCloudApplicationsCreateResponse201 {
  code: 0;
  data: unknown & { item: MessagingPushApplicationResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
