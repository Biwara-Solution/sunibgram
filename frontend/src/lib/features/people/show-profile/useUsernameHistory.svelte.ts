import { createQuery } from '@tanstack/svelte-query';
import { getUsernameHistory, type UsernameHistory } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';

export function useUsernameHistory(userId: () => number | string | null | undefined) {
  return createQuery<UsernameHistory>(() => ({
    queryKey: ['username-history', userId()],
    queryFn: () => getUsernameHistory(userId()!, auth.token!),
    enabled: !!auth.token && !!userId(),
    staleTime: 30_000,
  }));
}
