import type { FeedItemResponse, ThreadListResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function getThreadFeed(id: number | string, token: string): Promise<FeedItemResponse> {
  return api.get<FeedItemResponse>(`/api/threads/${id}`, token);
}

export type ReplySort = 'top' | 'recent';

export function getThreadChain(
  id: number | string,
  sort: ReplySort,
  params: CursorParams = {},
  token: string
): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/${id}/chain${cursorQuery(params, { sort })}`, token);
}
