export interface MessagingPushTemplateCreateRequest {
  templateCode: string;
  name: string;
  titleTemplate?: string;
  bodyTemplate?: string;
  defaultOptions?: Record<string, unknown>;
  status?: 'draft' | 'active' | 'disabled';
}
