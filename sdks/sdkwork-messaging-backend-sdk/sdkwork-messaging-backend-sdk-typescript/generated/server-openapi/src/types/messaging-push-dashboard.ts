import type { MessagingPushDashboardBreakdown } from './messaging-push-dashboard-breakdown';
import type { MessagingPushDashboardStatus } from './messaging-push-dashboard-status';
import type { MessagingPushDelivery } from './messaging-push-delivery';

export interface MessagingPushDashboard {
  rangeDays: number;
  from: string;
  to: string;
  totalMessages: string;
  sentMessages: string;
  partialMessages: string;
  failedMessages: string;
  totalDeliveries: string;
  deliveredDeliveries: string;
  failedDeliveries: string;
  successRate: number;
  byProvider: MessagingPushDashboardBreakdown[];
  byPlatform: MessagingPushDashboardBreakdown[];
  byStatus: MessagingPushDashboardStatus[];
  recentFailures: MessagingPushDelivery[];
}
