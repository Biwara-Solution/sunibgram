import type { ThreadListResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function getBookmarks(params: CursorParams = {}, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/bookmarks${cursorQuery(params)}`, token);
}
