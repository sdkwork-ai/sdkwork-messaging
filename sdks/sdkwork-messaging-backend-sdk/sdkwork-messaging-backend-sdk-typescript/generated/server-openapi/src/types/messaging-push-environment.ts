export interface MessagingPushEnvironment {
  environment: 'development' | 'test' | 'production';
  enabled: boolean;
  monthlyMessageQuota: string;
  rateLimitPerMinute: string;
  messageRetentionDays: string;
  createdAt: string;
  updatedAt: string;
  version: string;
}
