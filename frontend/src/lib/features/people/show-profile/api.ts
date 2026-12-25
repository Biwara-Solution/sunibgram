import { mapProfile, type UserProfile, type BackendProfileResponse } from '#lib/features/people/profile.ts';
import { api } from '#lib/platform/api/api.ts';

export async function getProfileByUserId(userId: number | string, token: string): Promise<UserProfile> {
  const raw = await api.get<BackendProfileResponse>(`/api/profile/${userId}`, token);
  return mapProfile(raw);
}

export interface UsernameChange {
  old_username: string;
  new_username: string;
  changed_at: string;
}

export interface UsernameHistory {
  count: number;
  changes: UsernameChange[];
}

export async function getUsernameHistory(
  userId: number | string,
  token: string
): Promise<UsernameHistory> {
  const raw = await api.get<{ count?: number; changes?: UsernameChange[] }>(
    `/api/profile/${userId}/username-history`,
    token
  );
  return { count: raw.count ?? 0, changes: raw.changes ?? [] };
}
