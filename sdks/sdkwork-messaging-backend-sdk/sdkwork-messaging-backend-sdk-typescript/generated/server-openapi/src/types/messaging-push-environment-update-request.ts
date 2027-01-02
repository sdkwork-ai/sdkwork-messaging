export interface MessagingPushEnvironmentUpdateRequest {
  enabled?: boolean;
  /** Monthly accepted-message quota; 0 means unlimited. */
  monthlyMessageQuota?: string;
  /** Per-minute send rate limit; 0 means unlimited. */
  rateLimitPerMinute?: string;
  /** Terminal message history retention in days; 0 means unlimited. */
  messageRetentionDays?: string;
  expectedVersion?: string;
}
