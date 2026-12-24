'use client';

import { useInfiniteQuery } from '@tanstack/react-query';
import { getMyReplies, getMyThreads, getReposts, getUserMedia } from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';
import { usePostList } from './usePostList';

const LISTS = { threads: getMyThreads, replies: getMyReplies, reposts: getReposts };

export type ProfileList = keyof typeof LISTS;

/** The reader's own lists are under "me", where a new post is added. */
export function useProfilePosts(userId: number, list: ProfileList) {
  const isOwn = useAuthStore((s) => s.user?.id) === userId;
  const key = ['threads', isOwn ? 'me' : userId, ...(list === 'threads' ? [] : [list])];
  return usePostList(key, (params, token) => LISTS[list](userId, params, token));
}

export function useProfileMedia(userId: number) {
  const token = useAuthStore((s) => s.token);
  return useInfiniteQuery({
    queryKey: ['user-media', userId],
    queryFn: ({ pageParam }) => getUserMedia(userId, { cursor: pageParam, limit: 30 }, token!),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ meta }) => meta.next_cursor,
    enabled: !!token,
    staleTime: 60_000,
  });
}
