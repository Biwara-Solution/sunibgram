import { createQuery } from '@tanstack/svelte-query';
import { getMyProfile } from './api.ts';
import type { UserProfile } from '#lib/features/people/profile.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';

export function useMyProfile() {
  return createQuery<UserProfile>(() => ({
    queryKey: ['profile', 'me'],
    queryFn: () => getMyProfile(auth.token!),
    enabled: !!auth.token,
    staleTime: 60_000,
  }));
}
