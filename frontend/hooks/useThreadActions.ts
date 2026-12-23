'use client';

import { useRef } from 'react';
import { useMutation, useQueryClient, type QueryClient, type InfiniteData } from '@tanstack/react-query';
import {
  likeThread, unlikeThread,
  bookmarkThread, unbookmarkThread,
  repostThread, unrepostThread,
  type ThreadListResponse, type ThreadItem,
} from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';
import { isRecord, isThreadListResponse, isInfiniteThreadListData } from '@/lib/threadCache';

function isThreadItem(value: unknown): value is ThreadItem {
  return isRecord(value) && typeof value.id === 'number' && isRecord(value.stats);
}

function effectiveThreadID(t: ThreadItem): number {
  if (t.type?.toLowerCase() === 'repost' && typeof t.original_thread_id === 'number') {
    return t.original_thread_id;
  }
  return t.id;
}

function updateThreadList(
  current: ThreadListResponse,
  threadId: number,
  updater: (thread: ThreadItem) => ThreadItem
): ThreadListResponse {
  return {
    ...current,
    data: current.data.map((thread) => (effectiveThreadID(thread) === threadId ? updater(thread) : thread)),
  };
}

function updateInfiniteThreadList(
  current: InfiniteData<ThreadListResponse>,
  threadId: number,
  updater: (thread: ThreadItem) => ThreadItem
): InfiniteData<ThreadListResponse> {
  return {
    ...current,
    pages: current.pages.map((page) => updateThreadList(page, threadId, updater)),
  };
}

function upsertThreadList(current: ThreadListResponse, thread: ThreadItem): ThreadListResponse {
  const existingIndex = current.data.findIndex((item) => item.id === thread.id);

  if (existingIndex >= 0) {
    return {
      ...current,
      data: current.data.map((item) => (item.id === thread.id ? thread : item)),
    };
  }

  return { ...current, data: [thread, ...current.data] };
}

function removeFromThreadList(current: ThreadListResponse, threadId: number): ThreadListResponse {
  return { ...current, data: current.data.filter((item) => item.id !== threadId) };
}

function updateLikesState(thread: ThreadItem, isLiked: boolean): ThreadItem {
  return {
    ...thread,
    is_liked: !isLiked,
    stats: {
      ...thread.stats,
      likes: Math.max(0, thread.stats.likes + (isLiked ? -1 : 1)),
    },
  };
}

function revertLikesState(thread: ThreadItem, isLiked: boolean): ThreadItem {
  return {
    ...thread,
    is_liked: isLiked,
    stats: {
      ...thread.stats,
      likes: Math.max(0, thread.stats.likes + (isLiked ? 1 : -1)),
    },
  };
}

function updateBookmarksState(thread: ThreadItem, isBookmarked: boolean): ThreadItem {
  return {
    ...thread,
    is_bookmarked: !isBookmarked,
    stats: {
      ...thread.stats,
      bookmarks: Math.max(0, thread.stats.bookmarks + (isBookmarked ? -1 : 1)),
    },
  };
}

function revertBookmarksState(thread: ThreadItem, isBookmarked: boolean): ThreadItem {
  return {
    ...thread,
    is_bookmarked: isBookmarked,
    stats: {
      ...thread.stats,
      bookmarks: Math.max(0, thread.stats.bookmarks + (isBookmarked ? 1 : -1)),
    },
  };
}

function updateRepostsState(thread: ThreadItem, isReposted: boolean): ThreadItem {
  return {
    ...thread,
    is_reposted: !isReposted,
    stats: {
      ...thread.stats,
      reposts: Math.max(0, thread.stats.reposts + (isReposted ? -1 : 1)),
    },
  };
}

function revertRepostsState(thread: ThreadItem, isReposted: boolean): ThreadItem {
  return {
    ...thread,
    is_reposted: isReposted,
    stats: {
      ...thread.stats,
      reposts: Math.max(0, thread.stats.reposts + (isReposted ? 1 : -1)),
    },
  };
}

function patchThreadCaches(
  queryClient: QueryClient,
  threadId: number,
  updater: (thread: ThreadItem) => ThreadItem
) {
  function patchAny(current: unknown): unknown {
    if (isInfiniteThreadListData(current)) return updateInfiniteThreadList(current, threadId, updater);
    if (isThreadListResponse(current)) return updateThreadList(current, threadId, updater);
    return current;
  }

  queryClient.setQueriesData({ queryKey: ['threads'] }, patchAny);
  queryClient.setQueriesData({ queryKey: ['likes'] }, patchAny);
  queryClient.setQueriesData({ queryKey: ['bookmarks'] }, patchAny);
  queryClient.setQueriesData({ queryKey: ['explore'] }, patchAny);
  queryClient.setQueriesData(
    { queryKey: ['thread-root'] },
    (current: unknown) => (isThreadItem(current) && effectiveThreadID(current) === threadId ? updater(current) : current)
  );
  queryClient.setQueriesData(
    { queryKey: ['thread-replies'] },
    (current: unknown) => (isInfiniteThreadListData(current) ? updateInfiniteThreadList(current, threadId, updater) : current)
  );
  queryClient.setQueriesData(
    { queryKey: ['thread'] },
    (current: unknown) => (isThreadItem(current) && effectiveThreadID(current) === threadId ? updater(current) : current)
  );
  queryClient.setQueriesData({ queryKey: ['community'] }, patchAny);
  queryClient.setQueriesData({ queryKey: ['communities', 'threads'] }, patchAny);
}

function patchInteractionList(
  queryClient: QueryClient,
  queryKey: readonly unknown[],
  thread: ThreadItem,
  action: 'add' | 'remove'
) {
  queryClient.setQueriesData(
    { queryKey },
    (current: unknown) => {
      if (!isThreadListResponse(current)) {
        return current;
      }

      return action === 'add'
        ? upsertThreadList(current, thread)
        : removeFromThreadList(current, thread.id);
    }
  );
}

export function useThreadActions(thread: ThreadItem) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  const effectiveId = thread.type?.toLowerCase() === 'repost' && typeof thread.original_thread_id === 'number'
    ? thread.original_thread_id
    : thread.id;

  const readCanonicalFlag = (key: 'is_liked' | 'is_bookmarked' | 'is_reposted'): boolean => {
    return thread[key] === true;
  };

  const likeIntentRef = useRef<boolean>(false);
  const bookmarkIntentRef = useRef<boolean>(false);
  const repostIntentRef = useRef<boolean>(false);

  const like = useMutation({
    mutationFn: async () => {
      if (!token) {
        throw new Error('Authentication token is required to like this thread.');
      }
      const isLiked = likeIntentRef.current;
      return isLiked ? unlikeThread(effectiveId, token) : likeThread(effectiveId, token);
    },
    onMutate: async () => {
      const isLiked = readCanonicalFlag('is_liked');
      likeIntentRef.current = isLiked;
      await Promise.all([
        queryClient.cancelQueries({ queryKey: ['threads'] }),
        queryClient.cancelQueries({ queryKey: ['likes'] }),
        queryClient.cancelQueries({ queryKey: ['bookmarks'] }),
        queryClient.cancelQueries({ queryKey: ['thread'] }),
        queryClient.cancelQueries({ queryKey: ['thread-chain'] }),
        queryClient.cancelQueries({ queryKey: ['explore'] }),
        queryClient.cancelQueries({ queryKey: ['community'] }),
        queryClient.cancelQueries({ queryKey: ['communities', 'threads'] }),
      ]);

      patchThreadCaches(queryClient, effectiveId, (current) => updateLikesState(current, isLiked));

      patchInteractionList(
        queryClient,
        ['likes'],
        updateLikesState(thread, isLiked),
        isLiked ? 'remove' : 'add'
      );
      return { isLiked };
    },
    onError: (_err, _vars, context) => {
      const isLiked = context?.isLiked ?? false;
      patchThreadCaches(queryClient, effectiveId, (current) => revertLikesState(current, isLiked));

      patchInteractionList(
        queryClient,
        ['likes'],
        revertLikesState(thread, isLiked),
        isLiked ? 'add' : 'remove'
      );
    },
    onSettled: async () => {
      await queryClient.invalidateQueries({ queryKey: ['likes'] });
    },
  });

  const bookmark = useMutation({
    mutationFn: async () => {
      if (!token) {
        throw new Error('Authentication token is required to bookmark this thread.');
      }
      const isBookmarked = bookmarkIntentRef.current;
      return isBookmarked ? unbookmarkThread(effectiveId, token) : bookmarkThread(effectiveId, token);
    },
    onMutate: async () => {
      const isBookmarked = readCanonicalFlag('is_bookmarked');
      bookmarkIntentRef.current = isBookmarked;
      await Promise.all([
        queryClient.cancelQueries({ queryKey: ['threads'] }),
        queryClient.cancelQueries({ queryKey: ['likes'] }),
        queryClient.cancelQueries({ queryKey: ['bookmarks'] }),
        queryClient.cancelQueries({ queryKey: ['thread'] }),
        queryClient.cancelQueries({ queryKey: ['thread-chain'] }),
        queryClient.cancelQueries({ queryKey: ['explore'] }),
        queryClient.cancelQueries({ queryKey: ['community'] }),
        queryClient.cancelQueries({ queryKey: ['communities', 'threads'] }),
      ]);

      patchThreadCaches(queryClient, effectiveId, (current) => updateBookmarksState(current, isBookmarked));

      patchInteractionList(
        queryClient,
        ['bookmarks'],
        updateBookmarksState(thread, isBookmarked),
        isBookmarked ? 'remove' : 'add'
      );
      return { isBookmarked };
    },
    onError: (_err, _vars, context) => {
      const isBookmarked = context?.isBookmarked ?? false;
      patchThreadCaches(queryClient, effectiveId, (current) => revertBookmarksState(current, isBookmarked));

      patchInteractionList(
        queryClient,
        ['bookmarks'],
        revertBookmarksState(thread, isBookmarked),
        isBookmarked ? 'add' : 'remove'
      );
    },
    onSettled: async () => {
      await queryClient.invalidateQueries({ queryKey: ['bookmarks'] });
    },
  });

  const repost = useMutation({
    mutationFn: async () => {
      if (!token) {
        throw new Error('Authentication token is required to repost this thread.');
      }
      const isReposted = repostIntentRef.current;
      return isReposted ? unrepostThread(effectiveId, token) : repostThread(effectiveId, token);
    },
    onMutate: async () => {
      const isReposted = readCanonicalFlag('is_reposted');
      repostIntentRef.current = isReposted;
      await Promise.all([
        queryClient.cancelQueries({ queryKey: ['threads'] }),
        queryClient.cancelQueries({ queryKey: ['thread'] }),
        queryClient.cancelQueries({ queryKey: ['thread-chain'] }),
        queryClient.cancelQueries({ queryKey: ['explore'] }),
        queryClient.cancelQueries({ queryKey: ['community'] }),
        queryClient.cancelQueries({ queryKey: ['communities', 'threads'] }),
      ]);

      patchThreadCaches(queryClient, effectiveId, (current) => updateRepostsState(current, isReposted));
      return { isReposted };
    },
    onError: (_err, _vars, context) => {
      const isReposted = context?.isReposted ?? false;
      patchThreadCaches(queryClient, effectiveId, (current) => revertRepostsState(current, isReposted));
    },
  });

  return { like, bookmark, repost };
}
