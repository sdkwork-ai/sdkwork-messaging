export interface MessagingPushEndpointUpdateRequest {
  token?: string;
  enabled?: boolean;
  optIn?: boolean;
  topics?: string[];
  locale?: string;
  timezone?: string;
  appVersion?: string;
  osVersion?: string;
}
