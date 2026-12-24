<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import ChatList from '#lib/components/chat/ChatList.svelte';
  import Conversation from '#lib/components/chat/Conversation.svelte';
  import Page from '#lib/components/layout/Page.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import { chat } from '#lib/stores/chat.svelte.ts';

  const roomId = $derived(Number(page.url.searchParams.get('room')) || null);
  let writing = $state(false);
  // Live events do not count messages as unread in the conversation on screen.
  $effect(() => {
    chat.activeRoomId = roomId;
    return () => (chat.activeRoomId = null);
  });
</script>

{#snippet pencil()}<button
    type="button"
    class="icon-button"
    aria-label="New message"
    title="New message"
    onclick={() => (writing = true)}
  >
    <Icon name="Pencil" size={21} />
  </button>{/snippet}

<div class="messages" data-show={roomId ? 'page' : 'list'}>
  <section aria-label="Messages">
    <Page title="Messages" extra={pencil} phoneExtra={pencil} isList={!!roomId}>
      <ChatList openId={roomId} onNew={() => (writing = true)} />
    </Page>
  </section>
  <section aria-label="Conversation">
    {#if roomId}
      <Conversation {roomId} />
    {:else}
      <div class="messages-middle">
        <Empty title="Pick a conversation" text="Or write to someone new. Everyone here is a verified student.">
          <button type="button" class="button is-solid" onclick={() => (writing = true)}> New message</button>
        </Empty>
      </div>
    {/if}
  </section>
  {#if writing}
    {#await import('#lib/components/chat/NewMessage.svelte') then { default: NewMessage }}
      <NewMessage
        onClose={() => (writing = false)}
        onOpen={(id) => {
          writing = false;
          void goto(`/messages?room=${id}`, { replace: !!roomId });
        }}
      />
    {/await}
  {/if}
</div>
