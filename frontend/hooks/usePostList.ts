'use client';

import { useEffect } from 'react';
import {
  replaceEqualDeep,
  useInfiniteQuery,
  useQueryClient,
  type InfiniteData,
  type QueryClient,
  type QueryKey,
} from '@tanstack/react-query';
import { cameBack } from '@/lib/cameBack';
import type { CursorParams, ThreadListResponse } from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';

interface CursorPage {
  meta: { next_cursor?: string };
}

const PAGE_SIZE = 20;
const MINUTE = 60_000;

interface PostListOptions {
  enabled?: boolean;
  /** How old a list may be before opening its page again loads the newest posts. */
  freshFor?: number;
}

// A like can land while the next page is loading. The pages that were already there keep it.
function keepLoadedPages(before: unknown, after: unknown): unknown {
  const old = before as InfiniteData<CursorPage> | undefined;
  const next = after as InfiniteData<CursorPage>;
  if (!old || next.pages.length <= old.pages.length) return replaceEqualDeep(before, after);
  return { ...next, pages: [...old.pages, ...next.pages.slice(old.pages.length)] };
}

/** Drops the pages after the first one and loads that one again. */
export function reloadFromTop(queryClient: QueryClient, queryKey: QueryKey) {
  queryClient.setQueryData<InfiniteData<CursorPage>>(
    queryKey,
    (old) => old && { pages: old.pages.slice(0, 1), pageParams: old.pageParams.slice(0, 1) },
  );
  void queryClient.invalidateQueries({ queryKey, exact: true });
}

/** Every endless list of posts, and Activity. The server says where the next page starts. */
export function usePostList<Page extends CursorPage = ThreadListResponse>(
  queryKey: QueryKey,
  fetchPage: (params: CursorParams, token: string) => Promise<Page>,
  { enabled = true, freshFor = MINUTE }: PostListOptions = {},
) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  // Back keeps every loaded page. Opening the page again starts from the top, and then only the
  // first page is loaded, not all the pages the reader had scrolled through.
  useEffect(() => {
    const state = queryClient.getQueryState<InfiniteData<CursorPage>>(queryKey);
    if (!state?.data || cameBack() || Date.now() - state.dataUpdatedAt < freshFor) return;
    reloadFromTop(queryClient, queryKey);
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

export type PostListQuery = ReturnType<typeof usePostList<ThreadListResponse>>;
