import type { MessagingPushPageInfo } from './messaging-push-page-info';
import type { MessagingPushTemplate } from './messaging-push-template';

export interface MessagingPushTemplateListResponse {
  items: MessagingPushTemplate[];
  pageInfo: MessagingPushPageInfo;
}
