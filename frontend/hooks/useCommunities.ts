'use client';

import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import {
  COMMUNITIES_PAGE_SIZE,
  getCommunity,
  getMyCommunities,
  getJoinedCommunities,
  getDiscoverCommunities,
  getCommunityMembers,
  getCommunityJoinRequests,
  getCommunityThreadsMedia,
  getCategories,
  getMyCommunitiesThreadsFeed,
  getExploreCommunitiesThreads,
  searchCommunityThreads,
  getCommunityAbout,
  getCommunityUsers,
  getPinnedCommunities,
  getCommunityThreads,
} from '@/lib/services/communities';
import { useAuthStore } from '@/stores/authStore';

export function useCommunity(id: number | undefined) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community', id],
    queryFn: () => getCommunity(id!, token!),
    enabled: !!token && !!id,
  });
}

export function useDiscoverCommunities({ query = '', categoryId }: { query?: string; categoryId?: string }) {
  const token = useAuthStore((s) => s.token);
  return useInfiniteQuery({
    queryKey: ['communities', 'discover', query, categoryId ?? null],
    queryFn: ({ pageParam }) => getDiscoverCommunities(token!, { query, categoryId, page: pageParam }),
    initialPageParam: 1,
    getNextPageParam: (last, _pages, page) => (last.length === COMMUNITIES_PAGE_SIZE ? page + 1 : undefined),
    // A community that grows between two pages can show up on both.
    select: (data) => [...new Map(data.pages.flat().map((c) => [c.community_id, c])).values()],
    enabled: !!token,
    staleTime: 60 * 1000,
  });
}

export function useMyCommunities() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['communities', 'mine'],
    queryFn: () => getMyCommunities(token!, { limit: 50 }),
    enabled: !!token,
  });
}

export function useJoinedCommunities() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['communities', 'joined'],
    queryFn: () => getJoinedCommunities(token!, { limit: 50 }),
    enabled: !!token,
  });
}

export function useCommunityMembers(communityId: number | undefined) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community', communityId, 'members'],
    queryFn: () => getCommunityMembers(communityId!, token!, { limit: 50 }),
    enabled: !!token && !!communityId,
  });
}

export function useCommunityRequests(communityId: number | undefined, enabled: boolean = true) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community', communityId, 'requests'],
    queryFn: () => getCommunityJoinRequests(communityId!, token!, { limit: 50 }),
    enabled: !!token && !!communityId && enabled,
  });
}

export function useCommunityThreadsLatest(communityId: number | undefined) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community', communityId, 'threads', 'latest'],
    queryFn: () => getCommunityThreads(communityId!, 'latest', token!, { limit: 20 }),
    enabled: !!token && !!communityId,
  });
}

export function useCommunityThreadsTop(communityId: number | undefined) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community', communityId, 'threads', 'top'],
    queryFn: () => getCommunityThreads(communityId!, 'top', token!, { limit: 20 }),
    enabled: !!token && !!communityId,
  });
}

export function useCommunityThreadsMedia(communityId: number | undefined) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community', communityId, 'threads', 'media'],
    queryFn: () => getCommunityThreadsMedia(communityId!, token!, { limit: 20 }),
    enabled: !!token && !!communityId,
  });
}

export function useCategories() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['categories'],
    queryFn: () => getCategories(token ?? undefined),
    staleTime: 10 * 60 * 1000,
  });
}

export function useMyCommunitiesThreadsFeed() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['communities', 'threads', 'feed'],
    queryFn: () => getMyCommunitiesThreadsFeed(token!, { limit: 20 }),
    enabled: !!token,
    staleTime: 2 * 60 * 1000,
  });
}

export function useExploreCommunitiesThreads(categoryId?: string) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['communities', 'threads', 'explore', categoryId ?? null],
    queryFn: () => getExploreCommunitiesThreads(token!, categoryId, { limit: 20 }),
    enabled: !!token,
    staleTime: 2 * 60 * 1000,
  });
}

export function useSearchCommunityThreadsTop(query: string) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['communities', 'threads', 'search', 'top', query],
    queryFn: () => searchCommunityThreads(token!, query, 'top', { limit: 20 }),
    enabled: !!token && query.trim().length > 0,
    staleTime: 60 * 1000,
  });
}

export function useSearchCommunityThreadsLatest(query: string) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['communities', 'threads', 'search', 'latest', query],
    queryFn: () => searchCommunityThreads(token!, query, 'latest', { limit: 20 }),
    enabled: !!token && query.trim().length > 0,
    staleTime: 60 * 1000,
  });
}

export function useCommunityAbout(communityId: number | undefined) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community', communityId, 'about'],
    queryFn: () => getCommunityAbout(communityId!, token!),
    enabled: !!token && !!communityId,
  });
}

export function useCommunityUsers(
  communityId: number | undefined,
  params: { role?: string; query?: string } = {}
) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community', communityId, 'users', params.role ?? null, params.query ?? ''],
    queryFn: () => getCommunityUsers(communityId!, { ...params, limit: 30 }, token!),
    enabled: !!token && !!communityId,
  });
}

export function useCommunityThreadsBySort(
  communityId: number | undefined,
  sort: 'latest' | 'top' | 'likes'
) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community', communityId, 'threads', 'sort', sort],
    queryFn: () => getCommunityThreads(communityId!, sort, token!, { limit: 20 }),
    enabled: !!token && !!communityId,
  });
}

export function usePinnedCommunities() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['communities', 'pins'],
    queryFn: () => getPinnedCommunities(token!, { limit: 50 }),
    enabled: !!token,
    staleTime: 2 * 60 * 1000,
  });
}
