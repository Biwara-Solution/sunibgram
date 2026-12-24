import type { ThreadListResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function getFacultyThreads(
  facultyId: number | string,
  params: CursorParams = {},
  token: string
): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/faculty${cursorQuery(params, { faculty_id: String(facultyId) })}`, token);
}
