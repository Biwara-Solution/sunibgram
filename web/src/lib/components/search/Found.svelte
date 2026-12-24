<script lang="ts" generics="T">
  import type { Snippet } from 'svelte';
  import EndlessList from '#lib/components/shared/EndlessList.svelte';
  import type { usePostList } from '#lib/hooks/usePostList.svelte.ts';
  import type { FoundPage } from '#lib/services/explore.ts';
  import Empty from '#lib/components/ui/Empty.svelte';
  import Failed from './Failed.svelte';

  interface FoundProps<T> {
    q: string;
    query: ReturnType<typeof usePostList<FoundPage<T>>>;
    class?: string;
    id: (item: T) => string | number;
    row: Snippet<[T]>;
  }
  let { q, query, class: className, id, row }: FoundProps<T> = $props();
</script>

<EndlessList {query} class={className} {id} {row}>
  {#snippet empty()}
    <Empty title={`Nothing for "${q}"`} text="Check the spelling, or try a shorter word." />
  {/snippet}
  {#snippet failed()}
    <Failed onRetry={() => void query.refetch()} />
  {/snippet}
</EndlessList>
