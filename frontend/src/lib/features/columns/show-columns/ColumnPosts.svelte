<script lang="ts" module>
  import { untrack } from 'svelte';
  import { useQueryClient, type InfiniteData, type QueryKey, createQuery } from '@tanstack/svelte-query';
  import { ApiError } from '#lib/platform/api/api.ts';
  import PostList from '#lib/features/posts/list/PostList.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { reloadFromTop, usePages } from '#lib/platform/lists/usePages.svelte.ts';
  import { searchPosts } from '#lib/features/explore/search/api.ts';
  import { getFeedPosts } from '#lib/features/feeds/show-feed/api.ts';
  import type { ViewPlace } from '#lib/features/insights/insights.ts';
  import { getBookmarks } from '#lib/features/collections/list-saved/posts.ts';
  import { getFacultyThreads } from '#lib/features/home/faculty/api.ts';
  import { getFeedNewCount, getThreads } from '#lib/features/home/for-you/api.ts';
  import { getFollowingThreads } from '#lib/features/home/following/api.ts';
  import { getLikes } from '#lib/features/posts/likes/api.ts';
  import { getMyThreads } from '#lib/features/people/show-profile/posts.ts';
  import type { CursorParams } from '#lib/platform/lists/cursor.ts';
  import type { ThreadListResponse } from '#lib/features/posts/post.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import { type PostColumn, canBeLive } from './columnPosts.ts';

  const MINUTE = 60_000;

  function sourceOf(kind: PostColumn, value: string, name: string, facultyId: number): Source {
    switch (kind) {
      case 'for-you':
        return {
          key: ['threads', 'feed'],
          fetch: getThreads,
          seenIn: 'for_you',
          empty: ['Your feed starts with people', 'Follow a few students or join a community.'],
          freshFor: 30 * MINUTE,
        };
      case 'following':
        return {
          key: ['threads', 'following'],
          fetch: getFollowingThreads,
          seenIn: 'following',
          empty: ['No posts yet', 'Posts from people you follow show here, newest first.'],
        };
      case 'faculty':
        return {
          key: ['threads', 'faculty', facultyId],
          fetch: (params, token) => getFacultyThreads(facultyId, params, token),
          seenIn: 'faculty',
          empty: ['No posts yet', 'Nobody in your faculty has posted.'],
        };
      case 'feed':
        return {
          key: ['feeds', 'posts', Number(value)],
          fetch: (params, token) => getFeedPosts(Number(value), params, token),
          seenIn: 'other',
          empty: ['No posts in this feed yet', 'New ones show here, newest first.'],
        };
      case 'search':
        return {
          key: ['explore', 'found', 'latest', value, {}],
          fetch: (params, token) => searchPosts('latest', value, {}, params, token),
          seenIn: 'search',
          empty: [`Nothing for "${value}"`, 'New posts with these words show here.'],
        };
      case 'profile':
        return {
          key: ['threads', Number(value)],
          fetch: (params, token) => getMyThreads(value, params, token),
          seenIn: 'profile',
          empty: ['No posts here', `${name} has not posted yet, or shows posts only to followers.`],
        };
      case 'saved':
        return {
          key: ['bookmarks', 'me'],
          fetch: getBookmarks,
          seenIn: 'other',
          empty: ['Nothing saved yet', 'Tap the bookmark under a post to keep it here.'],
        };
      case 'liked':
        return {
          key: ['likes', 'me'],
          fetch: getLikes,
          seenIn: 'other',
          empty: ['No likes yet', 'Posts you like collect here.'],
        };
    }
  }
</script>

<script lang="ts">
  interface Source {
    /** The same key as the page with these posts, so both share them. */
    key: QueryKey;
    fetch: (params: CursorParams, token: string) => Promise<ThreadListResponse>;
    seenIn: ViewPlace;
    empty: [title: string, text: string];
    freshFor?: number;
  }
  interface ColumnPostsProps {
    kind: PostColumn;
    value: string;
    name: string;
    live: boolean;
    facultyId: number;
    onRemove: () => void;
  }
  let { kind, value, name, live, facultyId, onRemove }: ColumnPostsProps = $props();
  let top = $state<HTMLDivElement>();
  const queryClient = useQueryClient();
  // A column never changes what it shows: a different one is a new component.
  const {
    key,
    fetch,
    seenIn,
    empty: words,
    freshFor,
  } = untrack(() => sourceOf(kind, value, name, facultyId));
  const query = usePages(
    () => key,
    fetch,
    () => ({ freshFor }),
  );
  const checkKey = ['column-news', ...key];
  const queryResult = createQuery(() => ({
    queryKey: checkKey,
    queryFn: async () => {
      const loaded = queryClient.getQueryData<InfiniteData<ThreadListResponse>>(key)?.pages ?? [];
      if (kind === 'for-you') return (await getFeedNewCount(loaded[0]?.meta.last_id ?? 0, auth.token!)).count > 0;
      const known = new Set(loaded.flatMap((page) => page.data.map((post) => post.id)));
      return (await fetch({ limit: 3 }, auth.token!)).data.some((post) => !known.has(post.id));
    },
    enabled: !!auth.token && query.isSuccess && canBeLive(kind),
    initialData: false,
    // The list was just loaded, so the first look can wait.
    staleTime: MINUTE,
    refetchInterval: live ? MINUTE : 3 * MINUTE,
    gcTime: 0,
    retry: false,
  }));
  const hasNew = $derived(queryResult.data);
  const showNew = () => {
    top?.parentElement?.scrollTo({ top: 0 });
    queryClient.setQueryData(checkKey, false);
    reloadFromTop(queryClient, key);
  };
  // Only at the top, so the text never moves while someone reads.
  $effect(() => {
    // Each look at the server is a new chance.
    void queryResult.dataUpdatedAt;
    if (!hasNew || !live) return;
    untrack(() => {
      if ((top?.parentElement?.scrollTop ?? 0) < 10) showNew();
    });
  });
  const isGone = $derived(kind === 'feed' && query.error instanceof ApiError && query.error.status === 404);
</script>

<div bind:this={top}></div>
{#if hasNew}
  <div class="new-posts">
    <button type="button" class="button" onclick={showNew}>Show new posts</button>
  </div>
{/if}
<PostList name={`column-${kind}-${value}`} {seenIn} {query}>
  {#snippet empty()}
    <Empty title={words[0]} text={words[1]} />
  {/snippet}
  {#snippet failed()}
    {#if isGone}
      <Empty title="No feed here" text="It was deleted, or its owner does not share it.">
        <button type="button" class="button" onclick={onRemove}>Remove column</button>
      </Empty>
    {:else}
      <Empty icon="AlertTriangle" title={`Couldn't load ${name}`}>
        <button type="button" class="button is-solid" onclick={() => void query.refetch()}>Try again</button>
      </Empty>
    {/if}
  {/snippet}
</PostList>
