<script lang="ts">
  import { goto } from '$app/navigation';
  import EventRow from '#lib/components/events/EventRow.svelte';
  import EventsLoading from '#lib/components/events/EventsLoading.svelte';
  import EndlessList from '#lib/components/shared/EndlessList.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { eventGroup, isOver } from '#lib/eventTime.ts';
  import { useCommunityEvents } from '#lib/hooks/useCommunityEvents.svelte.ts';
  import type { Community } from '#lib/services/communities.ts';

  /** The events of a community. Members see the ones they were invited to. */
  let { community, isAdmin }: { community: Community; isAdmin: boolean } = $props();
  const query = useCommunityEvents(() => community.community_id);
  let creating = $state(false);
  const hasEvents = $derived(!!query.data?.pages[0].data.length);
</script>

{#snippet create()}{#if isAdmin}
    <button type="button" class={hasEvents ? 'button is-small' : 'button is-solid'} onclick={() => (creating = true)}>
      Create an event
    </button>
  {/if}{/snippet}

{#if isAdmin && hasEvents}
  <div class="event-create">{@render create()}</div>
{/if}
<EndlessList
  {query}
  id={(event) => event.id}
  group={(event) => (isOver(event.end_time) ? 'Over' : eventGroup(event.start_time, false))}
>
  {#snippet row(event)}
    <EventRow full {event} href={`/community-events/${event.id}`} />
  {/snippet}{#snippet loading()}
    <EventsLoading />
  {/snippet}{#snippet empty()}
    <Empty
      icon="Calendar"
      title="No events yet"
      text={isAdmin
        ? 'Create one, and invite the people who should come.'
        : 'Events an admin invites you to show here.'}
    >
      {@render create()}
    </Empty>
  {/snippet}
</EndlessList>
{#if creating}
  {#await import('./CommunityEventForm.svelte') then { default: CommunityEventForm }}
    <CommunityEventForm
      {community}
      onClose={() => (creating = false)}
      onSaved={({ id }) => goto(`/community-events/${id}`)}
    />
  {/await}
{/if}
