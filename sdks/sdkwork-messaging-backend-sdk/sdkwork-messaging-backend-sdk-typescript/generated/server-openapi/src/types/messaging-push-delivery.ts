export interface MessagingPushDelivery {
  deliveryId: string;
  messageId: string;
  endpointId: string;
  externalUserId: string;
  provider: string;
  providerMessageId?: string;
  status: 'accepted' | 'queued' | 'sending' | 'sent' | 'delivered' | 'failed' | 'opened' | 'clicked' | 'cancelled' | 'expired';
  attemptCount: string;
  errorCode?: string;
  errorMessage?: string;
  queuedAt: string;
  sentAt?: string;
  deliveredAt?: string;
  openedAt?: string;
  failedAt?: string;
  createdAt: string;
  updatedAt: string;
}
