<script lang="ts" generics="T">
  import type { Snippet } from 'svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { useInfiniteScroll } from '#lib/hooks/useInfiniteScroll.svelte.ts';
  import type { usePostList } from '#lib/hooks/usePostList.svelte.ts';
  import type { FoundPage } from '#lib/services/explore.ts';
  import PeopleLoading from './PeopleLoading.svelte';

  interface EndlessListProps<T> {
    query: ReturnType<typeof usePostList<FoundPage<T>>>;
    id: (item: T) => string | number;
    row: Snippet<[T]>;
    /** Above the first row of each group of rows that share it. */
    group?: (item: T) => string;
    empty: Snippet;
    loading?: Snippet;
    /** Shown when the first page did not load. */
    failed?: Snippet;
    class?: string;
  }
  /** People, communities or events that load page by page. Posts have their own list. */
  let { query, id, row, group, empty, loading, failed, class: className }: EndlessListProps<T> = $props();
  const edge = useInfiniteScroll(() => ({
    enabled: !query.isFetchNextPageError,
    hasNextPage: query.hasNextPage,
    isFetchingNextPage: query.isFetchingNextPage,
    onLoadMore: () => void query.fetchNextPage(),
  }));
  // Something that moved up while the next page loaded is in both pages.
  const items = $derived([
    ...new Map(query.data?.pages.flatMap((page) => page.data).map((item) => [id(item), item])),
  ]);
</script>

{#if !query.data}
  {#if !query.isError}
    {#if loading}
      {@render loading()}
    {:else}
      <PeopleLoading />
    {/if}
  {:else if failed}
    {@render failed()}
  {:else}
    <Empty icon="AlertTriangle" title="Couldn't load this list">
      <button type="button" class="button is-solid" onclick={() => void query.refetch()}>Try again</button>
    </Empty>
  {/if}
{:else if items.length === 0}
  {@render empty()}
{:else}
  <ul class={className}>
    {#each items as [key, item], i (key)}
      {const title = $derived(group?.(item))}
      <li>
        {#if title && (i === 0 || title !== group?.(items[i - 1][1]))}
          <h2 class="search-title">{title}</h2>
        {/if}
        {@render row(item)}
      </li>
    {/each}
  </ul>
  <div {@attach edge}></div>
  {#if query.isFetchNextPageError && !query.isFetchingNextPage}
    <p role="alert" class="list-note">
      Couldn't load more.
      <button type="button" class="link" onclick={() => void query.fetchNextPage()}>Try again</button>
    </p>
  {/if}
{/if}
