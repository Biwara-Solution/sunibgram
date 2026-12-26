<script lang="ts">
  import { MediaQuery } from 'svelte/reactivity';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import Board from '#lib/features/columns/show-columns/Board.svelte';

  const isWide = new MediaQuery('(min-width: 1100px)');
</script>

{#snippet back()}<a href="/" class="button is-small">Back to one column</a>{/snippet}

<Page title="Columns" back={isWide.current ? undefined : '/'} extra={isWide.current ? back : undefined}>
  {#if !isWide.current}
    <Empty title="Columns need a wider window" text="Your columns come back when the window is wide enough.">
      {@render back()}
    </Empty>
  {:else if auth.user?.id}
    <Board />
  {/if}
</Page>
