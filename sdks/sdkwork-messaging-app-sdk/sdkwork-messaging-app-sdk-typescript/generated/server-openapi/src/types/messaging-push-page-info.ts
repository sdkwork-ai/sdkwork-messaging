export interface MessagingPushPageInfo {
  mode: 'offset';
  page: number;
  pageSize: number;
  totalItems: string;
  totalPages: number;
  nextCursor?: string | null;
  hasMore: boolean;
}
