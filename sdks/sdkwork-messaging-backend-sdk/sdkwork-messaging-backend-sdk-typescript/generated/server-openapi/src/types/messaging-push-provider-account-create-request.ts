export interface MessagingPushProviderAccountCreateRequest {
  provider: string;
  name: string;
  config?: Record<string, unknown>;
  secret: Record<string, unknown>;
  enabled?: boolean;
  isDefault?: boolean;
}
