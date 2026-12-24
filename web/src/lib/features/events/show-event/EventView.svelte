<script lang="ts">
  import { ApiError } from '#lib/platform/api/api.ts';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useEvent } from './useEvent.svelte.ts';
  import EventPageLoading from '#lib/features/events/EventPageLoading.svelte';
  import Open from './Open.svelte';
  import PostsAhead from './PostsAhead.svelte';

  let { id }: { id: string } = $props();
  const eventResult = useEvent(() => id);
  const { data: event, error, refetch } = $derived(eventResult);
  // An address with letters in it that make no id is a wrong link as well.
  const isGone = $derived(error instanceof ApiError && (error.status === 404 || error.status === 400));
</script>

{#if event}
  <Open {event} />
{:else}
  <Page title="Event" back="/events">
    {#if isGone}
      <Empty title="No event here" text="The link is wrong, or the organiser deleted it.">
        <a href="/events" class="button is-solid">See all events</a>
      </Empty>
    {:else if error}
      <Empty icon="AlertTriangle" title="Couldn't load this event">
        <button type="button" class="button is-solid" onclick={() => void refetch()}>Try again</button>
      </Empty>
    {:else}
      <EventPageLoading />
      <PostsAhead {id} />
    {/if}
  </Page>
{/if}
