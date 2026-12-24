import { createQuery } from '@tanstack/svelte-query';
import { untrack } from 'svelte';
import { searchShareUsers, type ShareUser } from '#lib/services/share.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

export function useDebouncedValue<T>(value: () => T, delay: () => number = () => 300) {
  let debounced = $state(untrack(value));
  $effect(() => {
    const next = value();
    const id = setTimeout(() => (debounced = next), delay());
    return () => clearTimeout(id);
  });
  return {
    get current() {
      return debounced;
    },
  };
}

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
