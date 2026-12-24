'use client';

import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import {
  getCategories,
  getBannedPeople,
  getCommunity,
  getCommunityJoinRequests,
  getCommunityMedia,
  getCommunityPeople,
  getCommunityThreads,
  type CommunityRole,
  type CommunitySort,
} from '@/lib/services/communities';
import { findCommunities } from '@/lib/services/explore';
import { useAuthStore } from '@/stores/authStore';
import { usePostList } from './usePostList';

export function useCommunity(id: number | undefined) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community', id],
    queryFn: () => getCommunity(id!, token!),
    enabled: !!token && !!id,
  });
}

export const joinedKey = ['communities', 'joined'];

/** The reader's own communities. The ones they keep on top come first, then the ones joined last. */
export function useJoinedCommunities() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: joinedKey,
    // shortcut: the first 100. Load more pages when someone is in more communities than that.
    queryFn: () => findCommunities({ membership: 'joined' }, { limit: 100 }, token!),
    enabled: !!token,
    select: ({ data }) => data,
  });
}

export function useCommunitiesToJoin(category: string) {
  return usePostList(['communities', 'join', category], (params, token) =>
    findCommunities({ membership: 'not_joined', category }, params, token),
  );
}

export function useFoundCommunities(q: string) {
  return usePostList(['communities', 'search', q], (params, token) => findCommunities({ q }, params, token));
}

export function useCategories() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['categories'],
    queryFn: () => getCategories(token ?? undefined),
    staleTime: 10 * 60_000,
    select: ({ data }) => data,
  });
}

export function useCommunityPosts(id: number, sort: CommunitySort) {
  return usePostList(['community', id, 'threads', sort], (params, token) => getCommunityThreads(id, sort, params, token));
}

export function useCommunityMedia(id: number) {
  const token = useAuthStore((s) => s.token);
  return useInfiniteQuery({
    queryKey: ['community', id, 'threads', 'media'],
    queryFn: ({ pageParam }) => getCommunityMedia(id, { cursor: pageParam, limit: 30 }, token!),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ meta }) => meta.next_cursor,
    enabled: !!token,
    staleTime: 60_000,
  });
}

export function useCommunityPeople(id: number, role?: CommunityRole, q = '') {
  return usePostList(['community', id, 'people', role ?? '', q], (params, token) => getCommunityPeople(id, { role, q }, params, token), {
    enabled: id > 0,
  });
}

export function useBannedPeople(id: number, enabled: boolean) {
  return usePostList(['community', id, 'banned'], (params, token) => getBannedPeople(id, params, token), { enabled });
}

export function useJoinRequests(id: number, enabled: boolean) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community', id, 'requests'],
    queryFn: () => getCommunityJoinRequests(id, token!),
    enabled: !!token && enabled,
    select: ({ data }) => data,
  });
}
