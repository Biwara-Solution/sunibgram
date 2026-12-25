<script lang="ts">
  import { untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import { ApiError } from '#lib/platform/api/api.ts';
  import { peopleCount, roomName } from '#lib/features/messages/chatText.ts';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import FacultyTag from '#lib/features/people/faculty/FacultyTag.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { useChatRoom } from '#lib/features/messages/list-chats/useChatRooms.svelte.ts';
  import RoomMenu from './RoomMenu.svelte';
  import Talk from './Talk.svelte';

  let { roomId }: { roomId: number } = $props();
  const chatRoomResult = useChatRoom(() => roomId);
  const { room, error, refetch } = $derived(chatRoomResult);
  const name = $derived(room && roomName(room));
  let title = $state<HTMLHeadingElement>();
  $effect(() => {
    if (name) document.title = `${name}, Sunibgram`;
  });
  // A phone does not put the cursor in the field, so the keyboard starts at the title there.
  $effect(() => {
    if (name && !document.activeElement?.closest('.message-field')) untrack(() => title)?.focus({ preventScroll: true });
  });
  const gone = $derived(error instanceof ApiError && (error.status === 403 || error.status === 404));
  const goBack = () => {
    if (window.history.length > 1) history.back();
    else void goto('/messages');
  };
</script>

{#if error}
  <div class="messages-middle">
    {#if gone}
      <Empty title="You are not in this conversation" text="The group was deleted, or you are no longer in it.">
        <a href="/messages" data-sveltekit-replacestate class="button"> All messages</a>
      </Empty>
    {:else}
      <Empty icon="AlertTriangle" title="Couldn't load messages">
        <button type="button" class="button is-solid" onclick={() => void refetch()}> Try again</button>
      </Empty>
    {/if}
  </div>
{:else}
  <header class="chat-head">
    <button type="button" class="icon-button" aria-label="Back" onclick={goBack}>
      <Icon name="ArrowLeft" size={22} />
    </button>
    {#if room}
      <Avatar
        username={name!}
        avatarUrl={room.other_user?.avatar_url ?? room.avatar_url}
        size={36}
        class={room.type === 'group' ? 'is-square' : undefined}
      />
      <div>
        <h1 bind:this={title} tabindex="-1">
          {#if room.other_user}<a href={`/profile/${room.other_user.user_id}`} class="link truncate">{name}</a>{:else}<span
              class="truncate">{name}</span
            >{/if}<FacultyTag name={room.other_user?.faculty_name} />
        </h1>
        <p class="truncate">
          {room.type === 'group' ? peopleCount(room.member_count) : room.other_user?.faculty_name}
        </p>
      </div>
    {:else}
      <span class="bone" style:width="160px" style:height="16px"></span>
    {/if}
    {#if room}
      <RoomMenu {room} />
    {/if}
  </header>
  {#key roomId}
    <Talk {roomId} {room} />
  {/key}
{/if}
