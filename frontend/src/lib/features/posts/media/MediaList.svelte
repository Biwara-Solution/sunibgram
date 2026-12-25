<script lang="ts">
  import type { Snippet } from 'svelte';
  import { useInfiniteScroll } from '#lib/ui/list/useInfiniteScroll.svelte.ts';
  import type { useProfileMedia } from '#lib/features/people/show-profile/useProfilePosts.svelte.ts';
  import MediaGrid from './MediaGrid.svelte';

  /** The photos and videos of a profile or a community, page by page. */
  let { query, empty }: { query: ReturnType<typeof useProfileMedia>; empty: Snippet } = $props();
  const { data, isError, refetch, hasNextPage, isFetchingNextPage, isFetchNextPageError, fetchNextPage } = $derived(query);
  const edge = useInfiniteScroll(() => ({
    enabled: !!data && !isError,
    isFetchNextPageError,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: () => void fetchNextPage(),
  }));
  const items = $derived(data?.pages.flatMap((page) => page.data).filter(({ media }) => media.length > 0) ?? []);
</script>

{#if !data && !isError}
  <div role="status" aria-label="Loading photos" class="media-grid">
    {#each { length: 9 }}
      <span class="bone" style:aspect-ratio="1" style:border-radius="0"></span>
    {/each}
  </div>
{:else}
  {#if data && items.length === 0 && !hasNextPage}
    {@render empty()}
  {/if}
  <MediaGrid threads={items.map(({ thread_id, media }) => ({ id: thread_id, media }))} />
  <div {@attach edge}></div>
  {#if isError}
    <p role="alert" class="list-note">
      Couldn't load {data ? 'more' : 'the photos'}.
      <button type="button" class="link" onclick={() => void (data ? fetchNextPage() : refetch())}>Try again</button>
    </p>
  {/if}
{/if}
