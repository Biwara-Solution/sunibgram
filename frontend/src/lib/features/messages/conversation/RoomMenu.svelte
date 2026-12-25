<script lang="ts">
  import { goto } from '$app/navigation';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import { useMuteRoom } from '#lib/features/messages/mute-chat/useMuteRoom.svelte.ts';
  import { useAccountAction } from '#lib/features/people/block-and-mute/useAccountAction.svelte.ts';
  import type { ChatRoom } from '#lib/features/messages/room.ts';

  let { room }: { room: ChatRoom } = $props();
  const mute = useMuteRoom();
  const other = $derived(room.other_user);
  const accountActionResult = useAccountAction(
    () => other?.user_id ?? 0,
    () => other?.username ?? '',
  );
  const { act } = $derived(accountActionResult);
  let opened = $state<'settings' | 'block'>();
  const close = () => (opened = undefined);
</script>

<Menu label="Conversation" style="margin-left: auto">
  {#snippet trigger(props)}
    <button {...props} class="icon-button" aria-label="Conversation options">
      <Icon name="MoreHorizontal" size={22} />
    </button>
  {/snippet}
  {#if other}
    <MenuItem icon="User" onSelect={() => goto(`/profile/${other.user_id}`)}>Go to profile</MenuItem>
  {/if}
  {#if room.type === 'group'}
    <MenuItem icon="Settings" onSelect={() => (opened = 'settings')}>Group settings</MenuItem>
  {/if}
  <MenuItem icon={room.is_muted ? 'Bell' : 'BellOff'} onSelect={() => mute.mutate({ roomId: room.room_id })}>
    {room.is_muted ? 'Unmute' : 'Mute'}
  </MenuItem>
  {#if other && !room.blocked_by}
    <hr />
    <MenuItem danger icon="Ban" onSelect={() => (opened = 'block')}>
      Block {other.username}
    </MenuItem>
  {/if}
</Menu>
{#if opened === 'settings'}
  {#await import('#lib/features/messages/group/GroupSettings.svelte') then { default: GroupSettings }}
    <GroupSettings {room} onClose={close} />
  {/await}
{/if}
{#if opened === 'block' && other}
  <Ask
    danger
    title={`Block ${other.username}?`}
    text="You cannot message each other or see each other's posts. They are not told."
    ok="Block"
    onOk={() => {
      act({ kind: 'block', on: true });
      close();
    }}
    onClose={close}
  />
{/if}
