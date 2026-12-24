<script lang="ts">
  import PostList from '#lib/components/feed/PostList.svelte';
  import { setFoundWords } from '#lib/components/post/postParts.ts';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { useFoundPosts } from '#lib/hooks/useSearch.svelte.ts';
  import type { PostFilters } from '#lib/services/explore.ts';
  import Failed from './Failed.svelte';

  interface FoundPostsProps {
    sort: 'top' | 'latest';
    q: string;
    filters: PostFilters;
  }
  let { sort, q, filters }: FoundPostsProps = $props();
  const query = useFoundPosts(
    () => sort,
    () => q,
    () => filters,
  );
  setFoundWords(() => q);
  const isFiltered = $derived(Object.keys(filters).length > 0);
</script>

<PostList {query} name={`search:${sort}:${q}:${JSON.stringify(filters)}`} seenIn="search">
  {#snippet empty()}
    <Empty
      title={`Nothing for "${q}"`}
      text={isFiltered
        ? 'No post fits these filters. Clear them to see more.'
        : 'Check the spelling, or try a shorter word.'}
    />
  {/snippet}
  {#snippet failed()}
    <Failed onRetry={() => void query.refetch()} />
  {/snippet}
</PostList>
