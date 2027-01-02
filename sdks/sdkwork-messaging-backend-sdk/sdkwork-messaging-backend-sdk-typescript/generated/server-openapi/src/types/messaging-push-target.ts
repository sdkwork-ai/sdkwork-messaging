export interface MessagingPushTarget {
  type: 'all' | 'user' | 'users' | 'topic' | 'device' | 'devices';
  value?: string;
  values?: string[];
}
