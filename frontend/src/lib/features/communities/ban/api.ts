import { url, type BannedPerson } from '#lib/features/communities/community.ts';
import type { ListPage } from '#lib/platform/lists/cursor.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function getBannedPeople(id: number, params: CursorParams, token: string): Promise<ListPage<BannedPerson>> {
  return api.get(url(id, `/bans${cursorQuery(params)}`), token);
}

export function banFromCommunity(id: number, userId: number, reason: string, token: string): Promise<unknown> {
  return api.put(url(id, `/bans/${userId}`), { reason }, token);
}

export function liftCommunityBan(id: number, userId: number, token: string): Promise<unknown> {
  return api.delete(url(id, `/bans/${userId}`), token);
}
