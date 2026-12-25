import type { ThreadListResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function archiveThread(id: number, on: boolean, token: string): Promise<void> {
  const path = `/api/threads/${id}/archive`;
  return on ? api.post(path, undefined, token) : api.delete(path, token);
}

export function getArchive(q: string, params: CursorParams, token: string): Promise<ThreadListResponse> {
  return api.get(`/api/threads/archive${cursorQuery(params, { q })}`, token);
}

/** How many posts would leave now if posts older than this were archived. */
export function countOldPosts(days: number, token: string): Promise<{ count: number }> {
  return api.get(`/api/threads/archive/old?days=${days}`, token);
}

/** Archives posts by themselves from this age, beginning now. 0 turns it off. */
export function setArchiveAfter(days: number, token: string): Promise<void> {
  return api.put('/api/threads/archive/after', { days }, token);
}
