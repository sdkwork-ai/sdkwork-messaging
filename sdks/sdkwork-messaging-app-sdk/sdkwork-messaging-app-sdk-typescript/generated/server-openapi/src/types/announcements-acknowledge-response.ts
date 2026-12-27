import type { MessagingAnnouncementReceiptResponse } from './messaging-announcement-receipt-response';

export interface AnnouncementsAcknowledgeResponse {
  code: 0;
  data: unknown & { item: MessagingAnnouncementReceiptResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
