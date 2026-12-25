<script lang="ts">
  import { lastLine, roomName, shortWhen } from '#lib/features/messages/chatText.ts';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import type { ChatRoom } from '#lib/features/messages/room.ts';
  import { chat } from '#lib/features/messages/chat.svelte.ts';
  import { parseTime } from '#lib/platform/time/time.ts';

  let { room, openId, myId }: { room: ChatRoom; openId: number | null; myId?: number } = $props();
  const name = $derived(roomName(room));
  const isGroup = $derived(room.type === 'group');
  const count = $derived(room.room_id === openId ? 0 : room.unread_count);
  const last = $derived(room.last_message);
  const typing = $derived(chat.typing.get(room.room_id)?.some((id) => id !== myId));
</script>

<a
  href={`/messages?room=${room.room_id}`}
  data-sveltekit-preload-data="false"
  data-sveltekit-replacestate={openId ? 'true' : 'false'}
  data-sveltekit-reset="false"
  class={['chat-row', count > 0 && 'is-unread']}
  aria-current={room.room_id === openId ? 'page' : undefined}
>
  <Avatar
    username={name}
    avatarUrl={room.other_user?.avatar_url ?? room.avatar_url}
    size={44}
    class={isGroup ? 'is-square' : undefined}
  />
  <span class="chat-row-text">
    <b class="truncate">{name}</b>
    <span class="truncate">{typing ? (isGroup ? 'Someone is typing' : 'Typing') : lastLine(room, myId)}</span>
  </span>
  <span class="chat-row-end">
    {#if last}
      <time>{shortWhen(parseTime(last.created_at))}</time>
    {/if}
    {#if count > 0}
      <span class="count-badge">
        {count > 99 ? '99+' : count}
        <span class="sr-only"> unread</span>
      </span>
    {:else if room.is_muted}
      <Icon name="BellOff" size={15} aria-label="Muted" />
    {/if}
  </span>
</a>
