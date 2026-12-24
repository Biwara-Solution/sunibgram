<script lang="ts" generics="T">
  import type { CreateQueryResult } from '@tanstack/svelte-query';
  import type { Snippet } from 'svelte';
  import Empty from '#lib/components/ui/Empty.svelte';

  interface LoadedProps<T> {
    query: CreateQueryResult<T>;
    children: Snippet<[T]>;
  }
  /** The rows of a settings page, once the server said what is chosen now. */
  let { query, children }: LoadedProps<T> = $props();
</script>

{#if query.data !== undefined}
  {@render children(query.data)}
{:else if query.isError}
  <Empty icon="AlertTriangle" title="Couldn't load your settings">
    <button type="button" class="button is-solid" onclick={() => void query.refetch()}> Try again</button>
  </Empty>
{:else}
  <div role="status" aria-label="Loading your settings" class="edit-profile">
    {#each [200, 260, 160] as width (width)}
      <span class="bone" style:width="{width}px" style:height="18px"></span>
    {/each}
  </div>
{/if}
