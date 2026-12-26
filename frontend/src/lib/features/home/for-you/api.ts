import type { ThreadListResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function getThreads(params: CursorParams = {}, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads${cursorQuery(params)}`, token);
}

export interface FeedNewCountResponse {
  count: number;
}

/** How many posts came after sinceId, up to 100. */
export function getFeedNewCount(sinceId: number, token: string): Promise<FeedNewCountResponse> {
  return api.get<FeedNewCountResponse>(`/api/threads/feed/new-count?since_id=${sinceId}`, token);
}
