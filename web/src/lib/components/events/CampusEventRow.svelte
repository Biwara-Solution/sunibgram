<script lang="ts" module>
  import { isOver } from '#lib/eventTime.ts';
  import type { EventItem, EventStatus } from '#lib/services/events.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';
  import { nameOf } from '#lib/utils.ts';
  import EventRow from './EventRow.svelte';
  import JoinButton from './JoinButton.svelte';

  /** What the organiser reads about an event that is not open yet. */
  const REVIEW: Partial<Record<EventStatus, string>> = {
    pending: 'Waiting for review',
    revision: 'Changes needed',
    declined: 'Declined',
  };
</script>

<script lang="ts">
  /** An event of the calendar, with the button to join it. */
  let { event }: { event: EventItem } = $props();
  const { id, type, status, organiser, going_count: going } = $derived(event);
  const isMine = $derived(auth.user?.id === organiser.user_id);
  const isCancelled = $derived(status === 'cancelled');
  const over = $derived(isOver(event.end_time));
  const review = $derived(isMine && REVIEW[status]);
</script>

{#snippet cancelled()}
  <b class="is-bad">Cancelled by the organiser</b>
{/snippet}

<EventRow full {event} href={`/events/${id}`} second={isCancelled ? cancelled : undefined}>
  {#snippet third()}
    {#if review}
      <b class={status === 'declined' ? 'is-bad' : undefined}>{review}</b>
    {:else}
      {isMine
        ? `Your event, ${going ?? 0} going`
        : `${nameOf(organiser.username)}, ${isCancelled ? type : over ? `${type}, over` : type}`}
    {/if}
  {/snippet}{#snippet action()}
    {#if !isMine && !isCancelled && !over}
      <JoinButton {event} class="is-small" />
    {/if}
  {/snippet}
</EventRow>
