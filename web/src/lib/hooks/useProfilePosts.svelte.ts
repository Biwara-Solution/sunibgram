import { createInfiniteQuery } from '@tanstack/svelte-query';
import { getMyReplies, getMyThreads, getReposts, getUserMedia } from '#lib/services/threads.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { usePostList } from './usePostList.svelte.ts';

const LISTS = { threads: getMyThreads, replies: getMyReplies, reposts: getReposts };

export type ProfileList = keyof typeof LISTS;

/** The reader's own lists are under "me", where a new post is added. */
export function useProfilePosts(userId: () => number, list: () => ProfileList) {
  const isOwn = $derived(auth.user?.id === userId());
  const key = $derived(['threads', isOwn ? 'me' : userId(), ...(list() === 'threads' ? [] : [list()])]);
  return usePostList(
    () => key,
    (params, token) => LISTS[list()](userId(), params, token),
  );
}

export function useProfileMedia(userId: () => number) {
  return createInfiniteQuery(() => ({
    queryKey: ['user-media', userId()],
    queryFn: ({ pageParam }) => getUserMedia(userId(), { cursor: pageParam, limit: 30 }, auth.token!),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ meta }) => meta.next_cursor,
    enabled: !!auth.token,
    staleTime: 60_000,
  }));
}
