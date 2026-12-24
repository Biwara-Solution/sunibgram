<script lang="ts">
  import Modal from '#lib/components/ui/Modal.svelte';
  import Problem from '#lib/components/ui/Problem.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useCreateGroupRoom, useCreatePrivateRoom } from '#lib/hooks/chat/useCreateChatRoom.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import PickPeople from './PickPeople.svelte';
  import { GROUP_NAME_MAX } from './newMessage.ts';
  import type { Person } from './pickPeople.ts';

  /** One person opens the conversation with them, more people start a group. */
  let { onClose, onOpen }: { onClose: () => void; onOpen: (roomId: number) => void } = $props();
  let chosen = $state<Person[]>([]);
  let name = $state('');
  const single = useCreatePrivateRoom();
  const group = useCreateGroupRoom();
  const isGroup = $derived(chosen.length > 1);
  const names = $derived(
    chosen
      .map((p) => p.username)
      .join(', ')
      .slice(0, GROUP_NAME_MAX),
  );
  const error = $derived(single.error ?? group.error);
  const start = () => {
    single.reset();
    group.reset();
    const done = { onSuccess: ({ room_id }: { room_id: number }) => onOpen(room_id) };
    if (isGroup) group.mutate({ name: name.trim() || names, memberIds: chosen.map((p) => p.id) }, done);
    else single.mutate(chosen[0].id, done);
  };
</script>

<Modal title="New message" width={460} {onClose}>
  {#snippet footer()}
    <form
      class="pick-foot"
      onsubmit={(e) => {
        e.preventDefault();
        start();
      }}
    >
      {#if isGroup}
        <label class="field">
          Group name<input
            value={name}
            maxlength={GROUP_NAME_MAX}
            placeholder={names}
            oninput={(e) => (name = e.currentTarget.value)}
          />
        </label>
      {/if}
      {#if error}
        <Problem>
          {errorText(error, isGroup ? "Couldn't start the group. Try again." : "Couldn't open the conversation.")}
        </Problem>
      {/if}
      <button
        type="submit"
        class="button is-solid"
        {...offWhile(chosen.length === 0 || single.isPending || group.isPending)}
      >
        {isGroup
          ? `Start group with ${chosen.length} people`
          : chosen[0]
            ? `Write to ${chosen[0].username}`
            : 'Choose someone'}
      </button>
    </form>
  {/snippet}
  <PickPeople {chosen} onChange={(value) => (chosen = value)} />
</Modal>
