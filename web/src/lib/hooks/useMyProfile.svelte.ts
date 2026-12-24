import { createQuery } from '@tanstack/svelte-query';
import { getMyProfile, type UserProfile } from '#lib/services/profile.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

export function useMyProfile() {
  return createQuery<UserProfile>(() => ({
    queryKey: ['profile', 'me'],
    queryFn: () => getMyProfile(auth.token!),
    enabled: !!auth.token,
    staleTime: 60_000,
  }));
}
