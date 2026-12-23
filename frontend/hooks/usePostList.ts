'use client';

import { useInfiniteQuery, type QueryKey } from '@tanstack/react-query';
import type { CursorParams, ThreadListResponse } from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';

const PAGE_SIZE = 20;

/** Every endless list of posts. The server says where the next page starts. */
export function usePostList(
  queryKey: QueryKey,
  fetchPage: (params: CursorParams, token: string) => Promise<ThreadListResponse>,
  enabled = true
) {
  const token = useAuthStore((s) => s.token);
  return useInfiniteQuery({
    queryKey,
    queryFn: ({ pageParam }) => {
      if (!token) throw new Error('Not signed in');
      return fetchPage({ cursor: pageParam, limit: PAGE_SIZE }, token);
    },
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (lastPage) => lastPage.meta.next_cursor,
    enabled: !!token && enabled,
    // Coming back to the window keeps the posts and the place the reader left.
    refetchOnWindowFocus: false,
  });
}
