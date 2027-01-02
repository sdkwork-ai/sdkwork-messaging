export interface MessagingPushEndpointRegisterRequest {
  endpointId?: string;
  externalUserId: string;
  deviceKey: string;
  platform: string;
  deviceType: string;
  provider: string;
  token: string;
  packageName?: string;
  locale?: string;
  timezone?: string;
  appVersion?: string;
  osVersion?: string;
  enabled?: boolean;
  optIn?: boolean;
  topics?: string[];
  metadata?: Record<string, unknown>;
}
