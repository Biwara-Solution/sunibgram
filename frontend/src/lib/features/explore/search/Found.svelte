<script lang="ts" generics="T">
  import type { Snippet } from 'svelte';
  import EndlessList from '#lib/ui/list/EndlessList.svelte';
  import type { Pages } from '#lib/platform/lists/usePages.svelte.ts';
  import type { ListPage } from '#lib/platform/lists/cursor.ts';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Failed from './Failed.svelte';

  interface FoundProps<T> {
    q: string;
    query: Pages<ListPage<T>>;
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
