export interface MessagingPushTemplateUpdateRequest {
  name: string;
  titleTemplate?: string;
  bodyTemplate?: string;
  defaultOptions?: Record<string, unknown>;
  status: 'draft' | 'active' | 'disabled';
  expectedVersion: string;
}
