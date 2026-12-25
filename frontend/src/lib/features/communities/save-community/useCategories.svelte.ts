import { createQuery } from '@tanstack/svelte-query';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getCategories } from './api.ts';

export function useCategories() {
  return createQuery(() => ({
    queryKey: ['categories'],
    queryFn: () => getCategories(auth.token ?? undefined),
    staleTime: 10 * 60_000,
    select: ({ data }) => data,
  }));
}
