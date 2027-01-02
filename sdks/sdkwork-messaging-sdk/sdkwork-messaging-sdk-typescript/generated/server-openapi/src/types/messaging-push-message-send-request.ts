import type { MessagingPushOptions } from './messaging-push-options';
import type { MessagingPushTarget } from './messaging-push-target';

export interface MessagingPushMessageSendRequest {
  templateCode?: string;
  variables?: Record<string, string>;
  title?: string;
  body?: string;
  data?: Record<string, string>;
  target: MessagingPushTarget;
  options?: MessagingPushOptions;
}
