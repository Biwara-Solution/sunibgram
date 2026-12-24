<script lang="ts">
  import { untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import { toast } from 'svelte-sonner';
  import { peopleCount, roomName } from '#lib/features/messages/chatText.ts';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useEndGroup } from './useChangeGroup.svelte.ts';
  import Add from './Add.svelte';
  import Look from './Look.svelte';
  import People from './People.svelte';
  import type { GroupSettingsProps } from './groupSettings.ts';

  let { room, onClose }: GroupSettingsProps = $props();
  let part = $state<'main' | 'look' | 'people' | 'add'>('main');
  let ending = $state<'leave' | 'delete'>();
  const name = $derived(roomName(room));
  // Fixed here, because the live event can close this window before the server answers.
  const id = untrack(() => room.room_id);
  let ended = '';
  const end = useEndGroup(
    () => id,
    (how) => {
      toast(how === 'delete' ? 'Group deleted' : `You left ${ended}`);
      void goto('/messages', { replace: true });
    },
  );
  const back = () => (part = 'main');
</script>

{#if part === 'look'}
  <Look {room} onClose={back} />
{:else if part === 'people'}
  <People {room} onAdd={() => (part = 'add')} onClose={back} />
{:else if part === 'add'}
  <Add {room} onClose={() => (part = 'people')} />
{:else}
  <Modal title="Group settings" width={460} {onClose}>
    <button type="button" class="setting-row" data-autofocus onclick={() => (part = 'look')}>
      <Icon name="Pencil" size={20} />
      <span> <b class="truncate">{name}</b>Change name or picture</span>
      <Icon name="ChevronRight" size={18} />
    </button>
    <button type="button" class="setting-row" onclick={() => (part = 'people')}>
      <Icon name="Users" size={20} />
      <span>
        <b>{peopleCount(room.member_count)}</b>
        {room.is_owner ? 'Add or remove people' : 'See or add people'}
      </span>
      <Icon name="ChevronRight" size={18} />
    </button>
    <div class="setting-buttons">
      <button type="button" class="button" onclick={() => (ending = 'leave')}> Leave group</button>
      {#if room.is_owner}
        <button type="button" class="button is-danger" onclick={() => (ending = 'delete')}> Delete group</button>
      {/if}
    </div>
    {#if ending}
      <Ask
        danger={ending === 'delete'}
        title={ending === 'delete' ? `Delete ${name}?` : `Leave ${name}?`}
        text={ending === 'delete'
          ? 'Every message goes away for everyone in it. You cannot undo this.'
          : 'You no longer see its messages. Someone in the group has to add you to come back.'}
        ok={ending === 'delete' ? 'Delete group' : 'Leave group'}
        busy={end.isPending}
        error={end.isError ? errorText(end.error, `Couldn't ${ending} the group. Try again.`) : undefined}
        onOk={() => {
          ended = name;
          end.mutate(ending!);
        }}
        onClose={() => {
          end.reset();
          ending = undefined;
        }}
      />
    {/if}
  </Modal>
{/if}
