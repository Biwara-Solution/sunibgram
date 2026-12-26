<script lang="ts">
  import { peopleCount } from '#lib/features/messages/chatText.ts';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useAddGroupMembers } from './useChangeGroup.svelte.ts';
  import { useGroupMembers } from './useGroupMembers.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import PickPeople from '#lib/features/messages/open-chat/PickPeople.svelte';
  import type { GroupSettingsProps } from './groupSettings.ts';
  import type { Person } from '#lib/features/messages/open-chat/pickPeople.ts';

  let { room, onClose }: GroupSettingsProps = $props();
  const groupMembersResult = useGroupMembers(() => room.room_id);
  const { data: members = [] } = $derived(groupMembersResult);
  let chosen = $state<Person[]>([]);
  const add = useAddGroupMembers(() => room.room_id);
</script>

<Modal title="Add people" closeLabel="Back" width={460} {onClose}>
  {#snippet footer()}
    <div class="pick-foot">
      {#if add.isError}
        <Problem>
          {errorText(add.error, "Couldn't add them. Try again.")}
        </Problem>
      {/if}
      <button
        type="button"
        class="button is-solid"
        {...offWhile(chosen.length === 0 || add.isPending)}
        onclick={() =>
          add.mutate(
            chosen.map((p) => p.id),
            { onSuccess: onClose },
          )}
      >
        {chosen.length ? `Add ${peopleCount(chosen.length)}` : 'Choose someone'}
      </button>
    </div>
  {/snippet}
  <PickPeople {chosen} onChange={(value) => (chosen = value)} leaveOut={members.map((m) => m.user_id)} />
</Modal>
