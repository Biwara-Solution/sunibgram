import { keepPreviousData, createQuery } from '@tanstack/svelte-query';
import { searchPeople, searchPosts, type PostFilters } from '#lib/services/explore.ts';
import { getFaculties } from '#lib/services/faculties.ts';
import { getTopics } from '#lib/services/hashtags.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { usePostList } from './usePostList.svelte.ts';

export function useFoundPosts(sort: () => 'top' | 'latest', q: () => string, filters: () => PostFilters) {
  return usePostList(
    () => ['explore', 'found', sort(), q(), filters()],
    (params, token) => searchPosts(sort(), q(), filters(), params, token),
  );
}

export function useFoundPeople(q: () => string) {
  return usePostList(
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

export function useTopics() {
  return createQuery(() => ({
    queryKey: ['explore', 'topics'],
    queryFn: () => getTopics(auth.token!),
    enabled: !!auth.token,
    staleTime: 5 * 60_000,
  }));
}

export function useFaculties() {
  return createQuery(() => ({
    queryKey: ['faculties'],
    queryFn: () => getFaculties(auth.token ?? undefined),
    staleTime: Infinity,
    select: ({ data }) => data,
  }));
}
