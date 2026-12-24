<script lang="ts">
  import { peopleCount } from '#lib/chatText.ts';
  import Avatar from '#lib/components/shared/Avatar.svelte';
  import FacultyTag from '#lib/components/shared/FacultyTag.svelte';
  import PeopleLoading from '#lib/components/shared/PeopleLoading.svelte';
  import Modal from '#lib/components/ui/Modal.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useAddGroupMembers, useRemoveGroupMember } from '#lib/hooks/chat/useCreateChatRoom.svelte.ts';
  import { useGroupMembers } from '#lib/hooks/chat/useGroupMembers.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import type { GroupMember } from '#lib/services/chat.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';
  import type { GroupSettingsProps } from './groupSettings.ts';

  let { room, onAdd, onClose }: GroupSettingsProps & { onAdd: () => void } = $props();
  const groupMembersResult = useGroupMembers(() => room.room_id);
  const { data: members, isError, refetch } = $derived(groupMembersResult);
  const remove = useRemoveGroupMember(() => room.room_id);
  const add = useAddGroupMembers(() => room.room_id);
  // Someone who was removed stays in the window, so a wrong tap is easy to repair.
  let removed = $state.raw<GroupMember[]>([]);
  const gone = $derived(removed.filter((r) => !members?.some((m) => m.user_id === r.user_id)));
  const failed = $derived(remove.isError ? remove.error : add.error);
  const change = (person: GroupMember) => {
    remove.reset();
    add.reset();
    if (gone.includes(person)) add.mutate([person.user_id]);
    else remove.mutate(person.user_id, { onSuccess: () => (removed = [...removed, person]) });
  };
</script>

<Modal title={peopleCount(room.member_count)} closeLabel="Back" width={460} {onClose}>
  {#snippet action()}
    <button type="button" class="button is-solid is-small" onclick={onAdd}> Add</button>
  {/snippet}
  {#if isError && !members}
    <p role="alert" class="error-text" style:padding="20px">
      Couldn't load people.
      <button type="button" onclick={() => void refetch()}> Try again</button>
    </p>
  {:else if !members}
    <PeopleLoading />
  {:else}
    <div class="people">
      {#if failed}
        <p role="alert" class="error-text" style:margin="12px 20px">
          {errorText(failed, "Couldn't change the group. Try again.")}
        </p>
      {/if}
      {#each [...members, ...gone] as m (m.user_id)}
        <div class="person-row">
          <Avatar username={m.username} avatarUrl={m.avatar_url} size={36} />
          <div>
            <p>
              <a href={`/profile/${m.user_id}`} class="link truncate">{m.username}</a><FacultyTag name={m.faculty_name} />
            </p>
            <p class="truncate">{m.user_id === auth.user?.id ? 'You' : gone.includes(m) ? 'Removed' : m.name}</p>
          </div>
          {#if room.is_owner && m.user_id !== auth.user?.id}
            <button
              type="button"
              class="button is-small"
              aria-label={gone.includes(m) ? `Add ${m.username} back` : `Remove ${m.username}`}
              {...offWhile(remove.isPending || add.isPending)}
              onclick={() => change(m)}
            >
              {gone.includes(m) ? 'Add back' : 'Remove'}
            </button>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
</Modal>
