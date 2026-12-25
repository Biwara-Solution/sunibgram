import { url, type Community, type CommunitySort } from '#lib/features/communities/community.ts';
import type { MediaPage } from '#lib/features/people/show-profile/posts.ts';
import type { ThreadListResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function getCommunity(id: number, token: string): Promise<Community> {
  return api.get(url(id), token);
}

export function getCommunityThreads(id: number, sort: CommunitySort, params: CursorParams, token: string): Promise<ThreadListResponse> {
  return api.get(url(id, `/threads${cursorQuery(params, { sort })}`), token);
}

export function getCommunityMedia(id: number, params: CursorParams, token: string): Promise<MediaPage> {
  return api.get(url(id, `/threads/media${cursorQuery(params)}`), token);
}
