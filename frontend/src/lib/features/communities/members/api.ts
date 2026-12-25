import { url, type CommunityRole, type CommunityPerson } from '#lib/features/communities/community.ts';
import type { ListPage } from '#lib/platform/lists/cursor.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function getCommunityPeople(
  id: number,
  filter: { role?: CommunityRole; q?: string },
  params: CursorParams,
  token: string,
): Promise<ListPage<CommunityPerson>> {
  return api.get(url(id, `/members${cursorQuery(params, filter)}`), token);
}

export function removeCommunityMember(id: number, userId: number, token: string): Promise<unknown> {
  return api.delete(url(id, `/members/${userId}`), token);
}

export function setCommunityRole(id: number, userId: number, role: CommunityRole, token: string): Promise<unknown> {
  return api.patch(url(id, `/members/${userId}/role`), { role }, token);
}
