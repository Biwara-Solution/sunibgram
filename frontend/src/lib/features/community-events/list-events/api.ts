import type { CommunityEventItem } from '#lib/features/community-events/event.ts';
import type { ListPage } from '#lib/platform/lists/cursor.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function getCommunityEvents(communityId: number, params: CursorParams, token: string): Promise<ListPage<CommunityEventItem>> {
  return api.get(`/api/communities/${communityId}/community-events${cursorQuery(params)}`, token);
}
