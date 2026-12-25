import { mapProfile, type UserProfile, type BackendProfileResponse } from '#lib/features/people/profile.ts';
import { api } from '#lib/platform/api/api.ts';

export async function getMyProfile(token: string): Promise<UserProfile> {
  const raw = await api.get<BackendProfileResponse>('/api/profile/me', token);
  return mapProfile(raw);
}
