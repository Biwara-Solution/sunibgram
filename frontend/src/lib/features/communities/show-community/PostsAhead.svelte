<script lang="ts">
  import { page } from '$app/state';
  import FirstPosts from './FirstPosts.svelte';

  // Asked for together with the community. The server refuses them for itself when they are for members only.
  let { id }: { id: number } = $props();
  const tab = page.url.searchParams.get('tab');
</script>

{#if tab === null || tab === 'top' || tab === 'newest'}
  <FirstPosts {id} sort={tab === 'newest' ? 'latest' : 'top'} />
{/if}
