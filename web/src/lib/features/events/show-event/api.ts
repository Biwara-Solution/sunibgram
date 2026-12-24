import type { EventDetail } from '#lib/features/events/event.ts';
import type { ThreadListResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function getEvent(id: string, token: string): Promise<EventDetail> {
  return api.get(`/api/events/${id}`, token);
}

export function getEventPosts(id: string, params: CursorParams, token: string): Promise<ThreadListResponse> {
  return api.get(`/api/events/${id}/threads${cursorQuery(params)}`, token);
}
