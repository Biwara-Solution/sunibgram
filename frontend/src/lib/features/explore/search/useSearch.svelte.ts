import { keepPreviousData, createQuery } from '@tanstack/svelte-query';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { searchPeople, searchPosts, type PostFilters } from './api.ts';

export function useFoundPosts(sort: () => 'top' | 'latest', q: () => string, filters: () => PostFilters) {
  return usePages(
    () => ['explore', 'found', sort(), q(), filters()],
    (params, token) => searchPosts(sort(), q(), filters(), params, token),
  );
}

export function useFoundPeople(q: () => string) {
  return usePages(
    () => ['explore', 'found', 'people', q()],
    (params, token) => searchPeople(q(), params, token),
    () => ({
      enabled: !!q(),
    }),
  );
}

/** People to pick while the reader types. */
export function usePeopleHints(text: () => string) {
  return createQuery(() => ({
    queryKey: ['explore', 'hints', text()],
    queryFn: () => searchPeople(text(), { limit: 5 }, auth.token!),
    enabled: !!auth.token && text() !== '',
    placeholderData: keepPreviousData,
    staleTime: 60_000,
  }));
}
