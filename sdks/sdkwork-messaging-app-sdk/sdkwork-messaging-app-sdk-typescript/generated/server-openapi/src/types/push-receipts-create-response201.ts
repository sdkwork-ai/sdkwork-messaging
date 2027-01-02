import type { MessagingPushReceiptResponse } from './messaging-push-receipt-response';

export interface PushReceiptsCreateResponse201 {
  code: 0;
  data: unknown & { item: MessagingPushReceiptResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
