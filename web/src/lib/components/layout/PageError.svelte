<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { useQueryClient } from '@tanstack/svelte-query';
  import Empty from '#lib/components/ui/Empty.svelte';

  const queryClient = useQueryClient();
  const retry = () => {
    // What could not be drawn may be in the cache, so it is loaded again.
    queryClient.removeQueries();
    void goto(page.url.href, { replace: true });
  };
</script>

{#if page.status === 404}
  <Empty title="This page does not exist" text="The link is wrong, or the page is gone.">
    <a href="/" class="button is-solid">Go to Home</a>
  </Empty>
{:else}
  <div role="alert">
    <Empty title="Couldn't show this page" icon="AlertTriangle">
      <button type="button" class="button is-solid" onclick={retry}>Try again</button>
    </Empty>
  </div>
{/if}
