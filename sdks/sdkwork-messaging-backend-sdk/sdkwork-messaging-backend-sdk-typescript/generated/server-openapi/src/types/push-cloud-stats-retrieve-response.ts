import type { MessagingPushDashboardResponse } from './messaging-push-dashboard-response';

export interface PushCloudStatsRetrieveResponse {
  code: 0;
  data: unknown & { item: MessagingPushDashboardResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
