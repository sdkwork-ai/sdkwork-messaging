export interface MessagingPushMessage {
  messageId: string;
  messageKey: string;
  title?: string;
  body?: string;
  data: Record<string, string>;
  options: Record<string, unknown>;
  target: { type: 'all' | 'user' | 'users' | 'topic' | 'device' | 'devices'; value?: string; values?: string[]; };
  templateCode?: string;
  status: 'accepted' | 'scheduled' | 'queued' | 'sending' | 'sent' | 'partial' | 'failed' | 'cancelled' | 'expired';
  totalCount: string;
  sentCount: string;
  deliveredCount: string;
  failedCount: string;
  openedCount: string;
  failureCode?: string;
  failureMessage?: string;
  scheduledAt?: string;
  startedAt?: string;
  completedAt?: string;
  createdBy: string;
  createdAt: string;
  updatedAt: string;
  version: string;
  idempotencyKey: string;
}
