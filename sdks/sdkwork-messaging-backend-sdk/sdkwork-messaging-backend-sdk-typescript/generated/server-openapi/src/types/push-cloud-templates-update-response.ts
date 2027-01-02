import type { MessagingPushTemplateResponse } from './messaging-push-template-response';

export interface PushCloudTemplatesUpdateResponse {
  code: 0;
  data: unknown & { item: MessagingPushTemplateResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
