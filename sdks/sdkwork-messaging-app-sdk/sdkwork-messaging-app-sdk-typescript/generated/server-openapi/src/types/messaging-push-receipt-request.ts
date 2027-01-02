export interface MessagingPushReceiptRequest {
  applicationId: string;
  environment: 'development' | 'test' | 'production';
  deliveryId?: string;
  messageId: string;
  endpointId?: string;
  eventType: 'delivered' | 'opened' | 'clicked';
}
