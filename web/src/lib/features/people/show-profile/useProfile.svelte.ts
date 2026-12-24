import { createQuery } from '@tanstack/svelte-query';
import { getProfileByUserId } from './api.ts';
import type { UserProfile } from '#lib/features/people/profile.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';

export function useProfile(userId: () => number | string | null | undefined) {
  return createQuery<UserProfile>(() => ({
    queryKey: ['profile', userId()],
    queryFn: () => getProfileByUserId(userId()!, auth.token!),
    enabled: !!auth.token && !!userId(),
    staleTime: 30_000,
  }));
}
