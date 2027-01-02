import type { MessagingPushMessageResponse } from './messaging-push-message-response';

export interface PushCloudMessagesRetrieveResponse {
  code: 0;
  data: unknown & { item: MessagingPushMessageResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
