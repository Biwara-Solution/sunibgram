import { api } from '../api.ts';
import type { FoundPage } from './explore.ts';
import type { Person } from './follows.ts';
import { cursorQuery, type CursorParams } from './threads.ts';

/** The latest first. */
export function getBlockedPeople(params: CursorParams, token: string): Promise<FoundPage<Person>> {
  return api.get<FoundPage<Person>>(`/api/users/me/blocks${cursorQuery(params)}`, token);
}

export function blockUser(userId: number | string, token: string): Promise<void> {
  return api.post<void>(`/api/users/${userId}/block`, undefined, token);
}

export function unblockUser(userId: number | string, token: string): Promise<void> {
  return api.delete<void>(`/api/users/${userId}/unblock`, token);
}
