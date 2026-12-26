<script lang="ts">
  import { goto } from '$app/navigation';
  import { toast } from 'svelte-sonner';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { isOver } from '#lib/features/events/eventTime.ts';
  import { useDeleteEvent } from './useDeleteEvent.svelte.ts';
  import type { EventDetail } from '#lib/features/events/event.ts';

  let { event, onClose }: { event: EventDetail; onClose: () => void } = $props();
  const remove = useDeleteEvent(() => event.id);
  const tellsPeople = $derived(event.status === 'approved' && !isOver(event.end_time) && !!event.going_count);
</script>

<Ask
  danger
  title={`Delete ${event.title}?`}
  text={tellsPeople ? 'Everyone who joined gets a notice. You cannot undo this.' : 'You cannot undo this.'}
  ok="Delete event"
  busy={remove.isPending}
  error={remove.isError ? errorText(remove.error, "Couldn't delete it. Try again.") : undefined}
  onOk={() =>
    remove.mutate(undefined, {
      onSuccess: () => {
        toast('Event deleted');
        void goto('/events', { replace: true });
      },
    })}
  {onClose}
/>
