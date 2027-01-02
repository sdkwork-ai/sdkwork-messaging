import type { MessagingPushUsageExportResponse } from './messaging-push-usage-export-response';

export interface PushCloudUsageListResponse {
  code: 0;
  data: unknown & { item: MessagingPushUsageExportResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
