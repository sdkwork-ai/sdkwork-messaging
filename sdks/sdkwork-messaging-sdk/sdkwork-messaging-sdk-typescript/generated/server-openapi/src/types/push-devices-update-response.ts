import type { MessagingPushEndpointResponse } from './messaging-push-endpoint-response';

export interface PushDevicesUpdateResponse {
  code: 0;
  data: unknown & { item: MessagingPushEndpointResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
