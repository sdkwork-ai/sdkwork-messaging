export interface MessagingPushProviderAccountUpdateRequest {
  name: string;
  config?: Record<string, unknown>;
  secret?: Record<string, unknown>;
  enabled: boolean;
  isDefault: boolean;
  expectedVersion: string;
}
