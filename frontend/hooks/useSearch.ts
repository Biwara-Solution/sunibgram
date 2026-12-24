'use client';

import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { searchEvents } from '@/lib/services/events';
import { searchCommunities, searchPeople, searchPosts, type PostFilters } from '@/lib/services/explore';
import { getFaculties } from '@/lib/services/faculties';
import { getTopics } from '@/lib/services/hashtags';
import { useAuthStore } from '@/stores/authStore';
import { usePostList } from './usePostList';

export function useFoundPosts(sort: 'top' | 'latest', q: string, filters: PostFilters) {
  return usePostList(['explore', 'found', sort, q, filters], (params, token) => searchPosts(sort, q, filters, params, token));
}

export function useFoundPeople(q: string) {
  return usePostList(['explore', 'found', 'people', q], (params, token) => searchPeople(q, params, token), {
    enabled: !!q,
  });
}

export function useFoundCommunities(q: string) {
  return usePostList(['explore', 'found', 'communities', q], (params, token) => searchCommunities(q, params, token));
}

export function useFoundEvents(q: string) {
  return usePostList(['explore', 'found', 'events', q], (params, token) => searchEvents(q, params, token));
}

/** People to pick while the reader types. */
export function usePeopleHints(text: string) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['explore', 'hints', text],
    queryFn: () => searchPeople(text, { limit: 5 }, token!),
    enabled: !!token && text !== '',
    placeholderData: keepPreviousData,
    staleTime: 60_000,
  });
}

export function useTopics() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['explore', 'topics'],
    queryFn: () => getTopics(token!),
    enabled: !!token,
    staleTime: 5 * 60_000,
  });
}

export function useFaculties() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['faculties'],
    queryFn: () => getFaculties(token ?? undefined),
    staleTime: Infinity,
    select: ({ data }) => data,
  });
}
