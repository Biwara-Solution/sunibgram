<script lang="ts" module>
  import CampusEventRow from '#lib/components/events/CampusEventRow.svelte';
  import EventsLoading from '#lib/components/events/EventsLoading.svelte';
  import EndlessList from '#lib/components/shared/EndlessList.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { eventGroup } from '#lib/eventTime.ts';
  import { useEvents } from '#lib/hooks/useEvents.svelte.ts';
  import type { EventFilters } from '#lib/services/events.ts';
  import { type When, address } from './parts.ts';

  const NOTHING: Record<When, [title: string, text: string]> = {
    upcoming: ['Nothing planned yet', 'Be the first to put something on the calendar.'],
    now: ['Nothing right now', 'Events show here while they are going on.'],
    past: ['No past events', 'Events move here when they are over.'],
  };
</script>

<script lang="ts">
  let { onCreate, ...filters }: EventFilters & { when: When; onCreate: () => void } = $props();
  const { when, show, campus } = $derived(filters);
  const [title, text] = $derived(
    show === 'joined'
      ? ['No joined events', 'Events you join show here, with a reminder the day before.']
      : show === 'mine'
        ? ['No events from you', 'Create one, and it shows here with the number of people going.']
        : campus
          ? ['Nothing at this campus', 'Look at the other campuses too.']
          : NOTHING[when],
  );
  const query = useEvents(() => filters);
</script>

<EndlessList
  {query}
  id={(event) => event.id}
  group={when === 'now' ? undefined : (event) => eventGroup(event.start_time, when === 'past')}
>
  {#snippet row(event)}
    <CampusEventRow {event} />
  {/snippet}{#snippet loading()}
    <EventsLoading />
  {/snippet}{#snippet empty()}
    <Empty icon={show ? undefined : 'Calendar'} {title} {text}>
      {#if show === 'joined' || (campus && show !== 'mine')}
        <a href={address({ when, show: '', campus: '' })} class="button">Show all events</a>
      {:else if when !== 'past'}
        <button type="button" class="button is-solid" onclick={onCreate}>Create an event</button>
      {/if}
    </Empty>
  {/snippet}
</EndlessList>
