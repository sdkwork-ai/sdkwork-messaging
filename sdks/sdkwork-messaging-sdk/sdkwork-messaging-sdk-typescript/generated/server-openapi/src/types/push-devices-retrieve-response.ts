import type { MessagingPushEndpointResponse } from './messaging-push-endpoint-response';

export interface PushDevicesRetrieveResponse {
  code: 0;
  data: unknown & { item: MessagingPushEndpointResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
