import { createQuery, createInfiniteQuery } from '@tanstack/svelte-query';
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
} from '#lib/services/communities.ts';
import { findCommunities } from '#lib/services/explore.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { usePostList } from './usePostList.svelte.ts';

export function useCommunity(id: () => number | undefined) {
  return createQuery(() => ({
    queryKey: ['community', id()],
    queryFn: () => getCommunity(id()!, auth.token!),
    enabled: !!auth.token && !!id(),
  }));
}

export const joinedKey = ['communities', 'joined'];

/** The reader's own communities. The ones they keep on top come first, then the ones joined last. */
export function useJoinedCommunities() {
  return createQuery(() => ({
    queryKey: joinedKey,
    // shortcut: the first 100. Load more pages when someone is in more communities than that.
    queryFn: () => findCommunities({ membership: 'joined' }, { limit: 100 }, auth.token!),
    enabled: !!auth.token,
    select: ({ data }) => data,
  }));
}

export function useCommunitiesToJoin(category: () => string) {
  return usePostList(
    () => ['communities', 'join', category()],
    (params, token) => findCommunities({ membership: 'not_joined', category: category() }, params, token),
  );
}

export function useFoundCommunities(q: () => string) {
  return usePostList(
    () => ['communities', 'search', q()],
    (params, token) => findCommunities({ q: q() }, params, token),
  );
}

export function useCategories() {
  return createQuery(() => ({
    queryKey: ['categories'],
    queryFn: () => getCategories(auth.token ?? undefined),
    staleTime: 10 * 60_000,
    select: ({ data }) => data,
  }));
}

export function useCommunityPosts(id: () => number, sort: () => CommunitySort) {
  return usePostList(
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

export function useCommunityPeople(
  id: () => number,
  role: () => CommunityRole | undefined = () => undefined,
  q: () => string = () => '',
) {
  return usePostList(
    () => ['community', id(), 'people', role() ?? '', q()],
    (params, token) => getCommunityPeople(id(), { role: role(), q: q() }, params, token),
    () => ({
      enabled: id() > 0,
    }),
  );
}

export function useBannedPeople(id: () => number, enabled: () => boolean) {
  return usePostList(
    () => ['community', id(), 'banned'],
    (params, token) => getBannedPeople(id(), params, token),
    () => ({ enabled: enabled() }),
  );
}

export function useJoinRequests(id: () => number, enabled: () => boolean) {
  return createQuery(() => ({
    queryKey: ['community', id(), 'requests'],
    queryFn: () => getCommunityJoinRequests(id(), auth.token!),
    enabled: !!auth.token && enabled(),
    select: ({ data }) => data,
  }));
}
