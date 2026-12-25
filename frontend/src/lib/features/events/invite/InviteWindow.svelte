<script lang="ts">
  import { useQueryClient, createMutation } from '@tanstack/svelte-query';
  import { toast } from 'svelte-sonner';
  import PickPeople from '#lib/features/messages/open-chat/PickPeople.svelte';
  import type { Person } from '#lib/features/messages/open-chat/pickPeople.ts';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { clock, longDay } from '#lib/features/events/eventTime.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { createPrivateRoom } from '#lib/features/messages/open-chat/api.ts';
  import { sendMessage } from '#lib/features/messages/send-message/api.ts';
  import type { EventItem } from '#lib/features/events/event.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';

  /** Sends the event to people in a message. */
  let { event, onClose }: { event: EventItem; onClose: () => void } = $props();
  const queryClient = useQueryClient();
  let chosen = $state<Person[]>([]);
  /** Sent again after a lost answer, a message keeps its key, so nobody gets it twice. */
  const keys = new Map<number, string | undefined>();
  const invite = createMutation(() => ({
    mutationFn: async () => {
      const text = `${event.title}\n${longDay(event.start_time)}, ${clock(event.start_time)}\n${window.location.origin}/events/${event.id}`;
      const missed: Person[] = [];
      for (const person of chosen) {
        if (!keys.has(person.id)) keys.set(person.id, crypto.randomUUID?.()); // missing on a page without https
        try {
          const { room_id } = await createPrivateRoom(person.id, auth.token!);
          await sendMessage(room_id, text, [], auth.token!, undefined, undefined, keys.get(person.id));
        } catch {
          missed.push(person);
        }
      }
      return missed;
    },
    onSuccess: (missed) => {
      void queryClient.invalidateQueries({ queryKey: ['chat', 'rooms', 'list'] });
      // Those who did not get it stay chosen, so nobody gets it twice.
      chosen = missed;
      if (missed.length > 0) return;
      toast('Invited');
      onClose();
    },
  }));
  const missed = $derived(invite.data?.map((person) => person.username).join(', '));
</script>

<Modal title="Invite people" width={460} {onClose}>
  {#snippet footer()}
    {#if missed}
      <Problem>
        Couldn't send it to {missed}.
      </Problem>
    {/if}
    <button
      type="button"
      class="button is-solid"
      style:margin-left="auto"
      {...offWhile(chosen.length === 0 || invite.isPending)}
      onclick={() => invite.mutate()}
    >
      {invite.isPending ? 'Sending' : missed ? 'Send again' : 'Send invitation'}
    </button>
  {/snippet}
  <PickPeople {chosen} onChange={(value) => (chosen = value)} leaveOut={[event.organiser.user_id]} />
</Modal>
