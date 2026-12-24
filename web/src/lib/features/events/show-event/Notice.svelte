<script lang="ts">
  import { dayMonth, isOver } from '#lib/features/events/eventTime.ts';
  import type { EventDetail } from '#lib/features/events/event.ts';

  /** Where the event stands, when it is not simply open. */
  let { event, onEdit }: { event: EventDetail; onEdit: () => void } = $props();
  const { status, review_note: note, end_time: end } = $derived(event);
</script>

{#if status === 'pending'}
  <div class="event-notice">
    <b>Waiting for review</b>
    <p>An admin will look at it. You can still edit it.</p>
  </div>
{:else if status === 'revision'}
  <div class="event-notice">
    <b>Changes needed</b>
    <p>{note || 'An admin asked for changes.'}</p>
    {#if !isOver(end)}
      <button type="button" class="button is-small" onclick={onEdit}>Edit and send again</button>
    {/if}
  </div>
{:else if status === 'declined'}
  <div class="event-notice">
    <b class="is-bad">Declined</b>
    <p>{note || 'An admin declined this event.'}</p>
  </div>
{:else if status === 'cancelled'}
  <div class="event-notice">
    <b class="is-bad">Cancelled by the organiser</b>
    <p>It will not take place.</p>
  </div>
{:else if isOver(end)}
  <div class="event-notice">
    <p>This event ended on {dayMonth(end)}. You can still read and reply to posts about it.</p>
  </div>
{/if}
