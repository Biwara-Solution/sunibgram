import { createQuery, createInfiniteQuery } from '@tanstack/svelte-query';
import type { CommunitySort } from '#lib/features/communities/community.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getCommunity, getCommunityMedia, getCommunityThreads } from './api.ts';

export function useCommunity(id: () => number | undefined) {
  return createQuery(() => ({
    queryKey: ['community', id()],
    queryFn: () => getCommunity(id()!, auth.token!),
    enabled: !!auth.token && !!id(),
  }));
}

export function useCommunityPosts(id: () => number, sort: () => CommunitySort) {
  return usePages(
    () => ['community', id(), 'threads', sort()],
    (params, token) => getCommunityThreads(id(), sort(), params, token),
  );
}

export function useCommunityMedia(id: () => number) {
  return createInfiniteQuery(() => ({
    queryKey: ['community', id(), 'threads', 'media'],
    queryFn: ({ pageParam }) => getCommunityMedia(id(), { cursor: pageParam, limit: 30 }, auth.token!),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ meta }) => meta.next_cursor,
    enabled: !!auth.token,
    staleTime: 60_000,
  }));
}
