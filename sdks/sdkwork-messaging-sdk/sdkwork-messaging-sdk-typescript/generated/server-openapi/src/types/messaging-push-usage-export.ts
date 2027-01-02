import type { MessagingPushUsageExportDaily } from './messaging-push-usage-export-daily';

export interface MessagingPushUsageExport {
  period: string;
  generatedAt: string;
  accepted: string;
  sent: string;
  delivered: string;
  failed: string;
  opened: string;
  daily: MessagingPushUsageExportDaily[];
}
