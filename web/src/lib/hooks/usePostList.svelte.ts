import {
  replaceEqualDeep,
  useQueryClient,
  type InfiniteData,
  type QueryClient,
  type QueryKey,
  createInfiniteQuery,
} from '@tanstack/svelte-query';
import { onMount } from 'svelte';
import { cameBack } from '#lib/cameBack.ts';
import type { CursorParams, ThreadListResponse } from '#lib/services/threads.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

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
  queryKey: () => QueryKey,
  fetchPage: (params: CursorParams, token: string) => Promise<Page>,
  options: () => PostListOptions = () => ({}),
) {
  const { enabled = true, freshFor = MINUTE } = $derived(options());
  const queryClient = useQueryClient();
  // Back keeps every loaded page. Opening the page again starts from the top, and then only the
  // first page is loaded, not all the pages the reader had scrolled through.
  onMount(() => {
    const state = queryClient.getQueryState<InfiniteData<CursorPage>>(queryKey());
    if (!state?.data || cameBack() || Date.now() - state.dataUpdatedAt < freshFor) return;
    reloadFromTop(queryClient, queryKey());
  });
  return createInfiniteQuery(() => ({
    queryKey: queryKey(),
    queryFn: ({ pageParam }) => {
      if (!auth.token) throw new Error('Not signed in');
      return fetchPage({ cursor: pageParam, limit: PAGE_SIZE }, auth.token);
    },
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (lastPage) => lastPage.meta.next_cursor,
    enabled: !!auth.token && enabled,
    structuralSharing: keepLoadedPages,
    staleTime: Infinity,
    gcTime: 30 * MINUTE,
    refetchOnWindowFocus: false,
  }));
}

export type PostListQuery = ReturnType<typeof usePostList<ThreadListResponse>>;
