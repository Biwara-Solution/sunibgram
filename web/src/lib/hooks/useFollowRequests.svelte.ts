import { createQuery } from '@tanstack/svelte-query';
import { getRequestedIds } from '#lib/services/follows.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

export const requestedKey = ['follow-requests', 'sent'];

/** True while a private account still has to answer. One small list serves every Follow button. */
export function useIsRequested(userId: () => number) {
  const queryResult = createQuery(() => ({
    queryKey: requestedKey,
    queryFn: () => getRequestedIds(auth.token!),
    enabled: !!auth.token,
    staleTime: Infinity,
    select: (ids) => ids.includes(userId()),
  }));
  const { data } = $derived(queryResult);
  return {
    get current() {
      return !!data;
    },
  };
}
