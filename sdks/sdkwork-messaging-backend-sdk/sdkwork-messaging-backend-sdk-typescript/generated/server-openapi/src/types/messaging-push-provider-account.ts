export interface MessagingPushProviderAccount {
  providerAccountId: string;
  provider: string;
  name: string;
  config: Record<string, unknown>;
  hasSecret: boolean;
  enabled: boolean;
  isDefault: boolean;
  createdAt: string;
  updatedAt: string;
  version: string;
}
