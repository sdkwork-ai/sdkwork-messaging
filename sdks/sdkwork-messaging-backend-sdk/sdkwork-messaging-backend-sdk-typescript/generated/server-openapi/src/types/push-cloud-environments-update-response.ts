import type { MessagingPushEnvironmentResponse } from './messaging-push-environment-response';

export interface PushCloudEnvironmentsUpdateResponse {
  code: 0;
  data: unknown & { item: MessagingPushEnvironmentResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
