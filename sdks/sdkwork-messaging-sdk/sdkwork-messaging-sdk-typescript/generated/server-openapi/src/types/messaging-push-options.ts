export interface MessagingPushOptions {
  badge?: number;
  sound?: string;
  imageUrl?: string;
  clickAction?: string;
  category?: string;
  threadId?: string;
  ttlSeconds?: number;
  collapseKey?: string;
  scheduledAt?: string;
  priority?: 'low' | 'normal' | 'high' | 'urgent';
  silent?: boolean;
}
