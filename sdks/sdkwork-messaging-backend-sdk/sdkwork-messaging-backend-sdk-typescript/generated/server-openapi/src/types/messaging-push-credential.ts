export interface MessagingPushCredential {
  credentialId: string;
  name: string;
  kind: 'server';
  keyPrefix: string;
  scopes: string[];
  status: 'active' | 'revoked';
  lastUsedAt?: string;
  revokedAt?: string;
  createdAt: string;
  plaintextKey?: string;
}
