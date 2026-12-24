<script lang="ts">
  import { ApiError } from '#lib/platform/api/api.ts';
  import EventPageLoading from '#lib/features/events/EventPageLoading.svelte';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useCommunityEvent } from './useCommunityEvent.svelte.ts';
  import Open from './Open.svelte';

  let { id }: { id: number } = $props();
  const communityEventResult = useCommunityEvent(() => id);
  const { data: event, error, refetch } = $derived(communityEventResult);
  const status = $derived(error instanceof ApiError ? error.status : undefined);
</script>

{#if event}
  <Open {event} />
{:else}
  <Page title="Event" back="/communities">
    {#if !(id > 0) || status === 404 || status === 400}
      <Empty title="No event here" text="The link is wrong, or an admin deleted it.">
        <a href="/communities" class="button is-solid">See your communities</a>
      </Empty>
    {:else if status === 403}
      <Empty icon="Lock" title="For invited people" text="Ask an admin of the community to invite you." />
    {:else if error}
      <Empty icon="AlertTriangle" title="Couldn't load this event">
        <button type="button" class="button is-solid" onclick={() => void refetch()}>Try again</button>
      </Empty>
    {:else}
      <EventPageLoading />
    {/if}
  </Page>
{/if}
