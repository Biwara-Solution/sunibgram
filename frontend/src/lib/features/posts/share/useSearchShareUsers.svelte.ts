import { createQuery } from '@tanstack/svelte-query';
import { useDebouncedValue } from '#lib/platform/lists/debounced.svelte.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { searchShareUsers, type ShareUser } from './share.ts';

export function useSearchShareUsers(query: () => string) {
  const debounced = useDebouncedValue(
    () => query().trim(),
    () => 300,
  );
  return createQuery<ShareUser[]>(() => ({
    queryKey: ['share-search', debounced.current],
    queryFn: () => {
      if (!auth.token) return Promise.resolve([]);
      return searchShareUsers(debounced.current, auth.token);
    },
    enabled: debounced.current.length > 0 && !!auth.token,
    staleTime: 30_000,
    placeholderData: (prev) => prev,
  }));
}
