import { api } from '../api';
import type { FoundPage } from './explore';
import type { Person } from './follows';
import { cursorQuery, type CursorParams } from './threads';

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
