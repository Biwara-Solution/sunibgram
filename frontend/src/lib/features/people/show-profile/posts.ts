import type { ThreadListResponse, ThreadMediaResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function getMyThreads(userId: number | string, params: CursorParams = {}, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/user/${userId}${cursorQuery(params)}`, token);
}

export function getMyReplies(userId: number | string, params: CursorParams = {}, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/user/${userId}/replies${cursorQuery(params)}`, token);
}

export function getReposts(userId: number | string, params: CursorParams = {}, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/user/${userId}/reposts${cursorQuery(params)}`, token);
}

export interface MediaPage {
  data: { thread_id: number; media: ThreadMediaResponse[] }[];
  meta: { next_cursor?: string };
}

export function getUserMedia(userId: number | string, params: CursorParams = {}, token: string): Promise<MediaPage> {
  return api.get<MediaPage>(`/api/threads/user/${userId}/media${cursorQuery(params)}`, token);
}
