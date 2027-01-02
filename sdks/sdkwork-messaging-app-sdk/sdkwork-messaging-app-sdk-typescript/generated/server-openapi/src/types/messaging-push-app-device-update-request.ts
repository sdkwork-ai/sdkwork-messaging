export interface MessagingPushAppDeviceUpdateRequest {
  applicationId: string;
  environment: 'development' | 'test' | 'production';
  token?: string;
  enabled?: boolean;
  optIn?: boolean;
  topics?: string[];
  locale?: string;
  timezone?: string;
  appVersion?: string;
  osVersion?: string;
}
