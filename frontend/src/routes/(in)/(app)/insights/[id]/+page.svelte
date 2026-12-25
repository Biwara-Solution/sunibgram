<script lang="ts">
  import { page } from '$app/state';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import PostNumbers from '#lib/features/insights/post-numbers/PostNumbers.svelte';

  const id = $derived(Number(page.params.id));
</script>

<Page title="Insights" back="/insights">
  {#key id}
    <PostNumbers {id} />
  {/key}
</Page>
