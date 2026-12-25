import { createQuery } from '@tanstack/svelte-query';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getFaculties } from './faculties.ts';

export function useFaculties() {
  return createQuery(() => ({
    queryKey: ['faculties'],
    queryFn: () => getFaculties(auth.token ?? undefined),
    staleTime: Infinity,
    select: ({ data }) => data,
  }));
}
