import type { MessagingPushCredential } from './messaging-push-credential';
import type { MessagingPushPageInfo } from './messaging-push-page-info';

export interface MessagingPushCredentialListResponse {
  items: MessagingPushCredential[];
  pageInfo: MessagingPushPageInfo;
}
