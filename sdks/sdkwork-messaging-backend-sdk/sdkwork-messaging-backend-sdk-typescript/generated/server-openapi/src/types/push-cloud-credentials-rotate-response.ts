import type { MessagingPushCredentialResponse } from './messaging-push-credential-response';

export interface PushCloudCredentialsRotateResponse {
  code: 0;
  data: unknown & { item: MessagingPushCredentialResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
