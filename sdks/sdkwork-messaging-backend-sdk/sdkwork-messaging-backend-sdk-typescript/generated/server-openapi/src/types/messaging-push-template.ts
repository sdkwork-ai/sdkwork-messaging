export interface MessagingPushTemplate {
  templateId: string;
  templateCode: string;
  name: string;
  titleTemplate?: string;
  bodyTemplate?: string;
  defaultOptions: Record<string, unknown>;
  status: 'draft' | 'active' | 'disabled';
  createdAt: string;
  updatedAt: string;
  version: string;
}
