import { api } from '#lib/platform/api/api.ts';
import type { ListPage } from '#lib/platform/lists/cursor.ts';
import type { Person } from '#lib/features/people/person.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

/** The latest first. */
export function getBlockedPeople(params: CursorParams, token: string): Promise<ListPage<Person>> {
  return api.get<ListPage<Person>>(`/api/users/me/blocks${cursorQuery(params)}`, token);
}

export function blockUser(userId: number | string, token: string): Promise<void> {
  return api.post<void>(`/api/users/${userId}/block`, undefined, token);
}

export function unblockUser(userId: number | string, token: string): Promise<void> {
  return api.delete<void>(`/api/users/${userId}/unblock`, token);
}
