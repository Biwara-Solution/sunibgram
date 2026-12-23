'use client';

import { useEffect } from 'react';
import {
  replaceEqualDeep,
  useInfiniteQuery,
  useQueryClient,
  type InfiniteData,
  type QueryKey,
} from '@tanstack/react-query';
import { cameBack } from '@/lib/cameBack';
import type { CursorParams, ThreadListResponse } from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';

const PAGE_SIZE = 20;
const MINUTE = 60_000;

interface PostListOptions {
  enabled?: boolean;
  /** How old a list may be before opening its page again loads the newest posts. */
  freshFor?: number;
}

// A like can land while the next page is loading. The pages that were already there keep it.
function keepLoadedPages(before: unknown, after: unknown): unknown {
  const old = before as InfiniteData<ThreadListResponse> | undefined;
  const next = after as InfiniteData<ThreadListResponse>;
  if (!old || next.pages.length <= old.pages.length) return replaceEqualDeep(before, after);
  return { ...next, pages: [...old.pages, ...next.pages.slice(old.pages.length)] };
}

/** Every endless list of posts. The server says where the next page starts. */
export function usePostList(
  queryKey: QueryKey,
  fetchPage: (params: CursorParams, token: string) => Promise<ThreadListResponse>,
  { enabled = true, freshFor = MINUTE }: PostListOptions = {},
) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  // Back keeps every loaded page. Opening the page again starts from the top, and then only the
  // first page is loaded, not all the pages the reader had scrolled through.
  useEffect(() => {
    const state = queryClient.getQueryState<InfiniteData<ThreadListResponse>>(queryKey);
    if (!state?.data || cameBack() || Date.now() - state.dataUpdatedAt < freshFor) return;
    const { pages, pageParams } = state.data;
    queryClient.setQueryData(queryKey, { pages: pages.slice(0, 1), pageParams: pageParams.slice(0, 1) });
    void queryClient.invalidateQueries({ queryKey, exact: true });
    // Only when the page opens.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return useInfiniteQuery({
    queryKey,
    queryFn: ({ pageParam }) => {
      if (!token) throw new Error('Not signed in');
      return fetchPage({ cursor: pageParam, limit: PAGE_SIZE }, token);
    },
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (lastPage) => lastPage.meta.next_cursor,
    enabled: !!token && enabled,
    structuralSharing: keepLoadedPages,
    staleTime: Infinity,
    gcTime: 30 * MINUTE,
    refetchOnWindowFocus: false,
  });
}

export type PostListQuery = ReturnType<typeof usePostList>;
