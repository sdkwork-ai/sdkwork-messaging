export interface MessagingPushEndpoint {
  endpointId: string;
  externalUserId: string;
  deviceKey: string;
  platform: string;
  deviceType: string;
  provider: string;
  packageName?: string;
  locale?: string;
  timezone?: string;
  appVersion?: string;
  osVersion?: string;
  enabled: boolean;
  optIn: boolean;
  status: 'active' | 'invalidated' | 'unregistered';
  topics: string[];
  lastSeenAt?: string;
  invalidatedAt?: string;
  createdAt: string;
  updatedAt: string;
}
