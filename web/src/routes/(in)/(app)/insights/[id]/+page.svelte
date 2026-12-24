<script lang="ts">
  import { page } from '$app/state';
  import Page from '#lib/components/layout/Page.svelte';
  import PostNumbers from './PostNumbers.svelte';

  const id = $derived(Number(page.params.id));
</script>

<Page title="Insights" back="/insights">
  {#key id}
    <PostNumbers {id} />
  {/key}
</Page>
