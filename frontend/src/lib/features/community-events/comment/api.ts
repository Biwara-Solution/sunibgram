import type { CommunityEventComment } from '#lib/features/community-events/event.ts';
import type { ListPage } from '#lib/platform/lists/cursor.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

const comments = (id: number, commentId?: number) =>
  `/api/community-events/${id}/comments${commentId ? `/${commentId}` : ''}`;

/** Newest first. */
export function getCommunityEventComments(id: number, params: CursorParams, token: string): Promise<ListPage<CommunityEventComment>> {
  return api.get(comments(id) + cursorQuery(params), token);
}

export function addCommunityEventComment(id: number, content: string, token: string, key?: string): Promise<CommunityEventComment> {
  return api.post(comments(id), { content }, token, false, key);
}

export function editCommunityEventComment(id: number, commentId: number, content: string, token: string): Promise<CommunityEventComment> {
  return api.put(comments(id, commentId), { content }, token);
}

export function deleteCommunityEventComment(id: number, commentId: number, token: string): Promise<unknown> {
  return api.delete(comments(id, commentId), token);
}

export function pinCommunityEventComment(id: number, commentId: number, on: boolean, token: string): Promise<unknown> {
  const path = `${comments(id, commentId)}/pin`;
  return on ? api.post(path, undefined, token) : api.delete(path, token);
}
