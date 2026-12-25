<script lang="ts" module>
  import { isOver } from '#lib/features/events/eventTime.ts';
  import type { EventItem, EventStatus } from '#lib/features/events/event.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import { nameOf } from '#lib/ui/text/names.ts';
  import EventRow from '#lib/features/events/EventRow.svelte';
  import JoinButton from '#lib/features/events/join/JoinButton.svelte';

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
