import { createQuery } from '@tanstack/svelte-query';
import { getProfileByUserId, type UserProfile } from '#lib/services/profile.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

export function useProfile(userId: () => number | string | null | undefined) {
  return createQuery<UserProfile>(() => ({
    queryKey: ['profile', userId()],
    queryFn: () => getProfileByUserId(userId()!, auth.token!),
    enabled: !!auth.token && !!userId(),
    staleTime: 30_000,
  }));
}
