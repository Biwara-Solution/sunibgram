<script lang="ts">
  import { untrack } from 'svelte';
  import { useQueryClient } from '@tanstack/svelte-query';
  import { roomName } from '#lib/features/messages/chatText.ts';
  import EmojiPanel from '#lib/features/posts/create-post/EmojiPanel.svelte';
  import type { Attachment } from '#lib/features/posts/create-post/parts.ts';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import { setRoomUnread } from '#lib/features/messages/chatCache.ts';
  import { useChatMessages } from './useChatMessages.svelte.ts';
  import { useDeleteMessage } from '#lib/features/messages/unsend-message/useDeleteMessage.svelte.ts';
  import { useGroupMembers } from '#lib/features/messages/group/useGroupMembers.svelte.ts';
  import { useMarkRead } from '#lib/features/messages/mark-read/useMarkRead.svelte.ts';
  import { useAddReaction, useRemoveReaction, useSwapReaction } from '#lib/features/messages/react/useReactToMessage.svelte.ts';
  import { discardOutgoing, useSendMessage } from '#lib/features/messages/send-message/useSendMessage.svelte.ts';
  import type { ChatMessage, ChatRoom } from '#lib/features/messages/room.ts';
  import type { OutgoingMessage } from '#lib/features/messages/send-message/api.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import { chat } from '#lib/features/messages/chat.svelte.ts';
  import Blocked from './Blocked.svelte';
  import MessageField from '#lib/features/messages/send-message/MessageField.svelte';
  import Messages from './Messages.svelte';
  import type { MessageAction } from './message.ts';
  import type { Working } from '#lib/features/messages/send-message/messageField.ts';

  /** The messages and the field under them. */
  let { roomId, room }: { roomId: number; room?: ChatRoom } = $props();
  const queryClient = useQueryClient();
  const myId = $derived(auth.user?.id ?? 0);
  // This component is made again for each room. A fixed number keeps a late answer away from the next room.
  const id = untrack(() => roomId);
  const query = useChatMessages(() => id);
  const isGroup = $derived(room?.type === 'group');
  const groupMembersResult = useGroupMembers(() => (isGroup ? id : null));
  const { data: members } = $derived(groupMembersResult);
  let visible = $state(!document.hidden);
  let talk: HTMLDivElement;
  const sendMessageResult = useSendMessage(() => id);
  const { send, sendAgain } = $derived(sendMessageResult);
  const markReadResult = useMarkRead();
  const { mutate: markRead } = $derived(markReadResult);
  const remove = useDeleteMessage(() => id);
  const addReactionResult = useAddReaction(() => id);
  const { mutate: addReaction } = $derived(addReactionResult);
  const removeReactionResult = useRemoveReaction(() => id);
  const { mutate: removeReaction } = $derived(removeReactionResult);
  const swapReactionResult = useSwapReaction(() => id);
  const { mutate: swapReaction } = $derived(swapReactionResult);
  let working = $state<Working>();
  let asked = $state<{ action: 'react' | 'delete'; message: ChatMessage }>();
  const close = () => (asked = undefined);
  const outgoing = $derived(chat.outgoing.filter((m) => m.room_id === roomId));
  const other = $derived(room?.other_user);
  const names = $derived(new Map((other ? [other] : (members ?? [])).map((p) => [p.user_id, p.username])));
  const closed = $derived(!!room?.blocked_by);
  const unread = $derived(room?.unread_count);
  const newestFromOthers = $derived(
    query.data?.pages.flatMap((p) => p.data).find((m) => m.sender.id !== myId)?.chat_id,
  );
  $effect(() => {
    void unread; // a count that comes back is marked again
    const chatId = newestFromOthers;
    if (!visible || closed || !chatId) return;
    untrack(() => {
      setRoomUnread(queryClient, id, false);
      markRead({ roomId: id, chatId });
    });
  });
  const onAction = (action: MessageAction, message: ChatMessage) => {
    if (action === 'reply' || action === 'edit') working = { on: action, message };
    else asked = { action, message };
  };
  const stopWorking = () => (working = undefined);
  /** Everyone has one reaction for a message. The same one again takes it back. */
  const react = (message: ChatMessage, emoji: string) => {
    const chatId = message.chat_id;
    const old = message.reactions?.find((r) => r.user_ids.includes(myId))?.emoji;
    if (old === emoji) removeReaction({ chatId, emoji });
    else if (old) swapReaction({ chatId, oldEmoji: old, newEmoji: emoji });
    else addReaction({ chatId, emoji });
  };
  const sendDraft = ({ text, files = [], gif }: { text?: string; files?: Attachment[]; gif?: string }) => {
    const quoted = working?.on === 'reply' ? working.message : undefined;
    send({
      message: text ?? null,
      gif_url: gif,
      files: files.map((f) => f.file),
      media: files.map((f, i) => ({ media_id: -1 - i, url: f.url, media_type: f.file.type, file_size: f.file.size })),
      reply_to: quoted && {
        chat_id: quoted.chat_id,
        sender: quoted.sender,
        message: quoted.message,
        gif_url: quoted.gif_url,
      },
    });
    stopWorking();
    talk.querySelector('.messages-scroll')?.scrollTo({ top: 0 });
  };
</script>

<svelte:document onvisibilitychange={() => (visible = !document.hidden)} />

<div bind:this={talk} class="chat-talk">
  <Messages
    {query}
    {outgoing}
    {myId}
    {isGroup}
    {names}
    {roomId}
    {closed}
    {onAction}
    onReact={react}
    onSendAgain={(m: OutgoingMessage) => sendAgain(m)}
    onDiscard={discardOutgoing}
  />
  {#if room}
    {#if room.blocked_by}
      <Blocked {room} />
    {:else}
      <MessageField {roomId} name={roomName(room)} {working} onStopWorking={stopWorking} onSend={sendDraft} />
    {/if}
  {/if}
  {#if asked?.action === 'react'}
    <Modal title="React" width={380} onClose={close}>
      <div style:padding="4px 12px">
        <EmojiPanel
          onEmoji={(emoji) => {
            react(asked!.message, emoji);
            close();
          }}
        />
      </div>
    </Modal>
  {/if}
  {#if asked?.action === 'delete'}
    <Ask
      danger
      title="Delete this message?"
      text="It goes away for everyone in this conversation. You cannot undo this."
      ok="Delete message"
      onOk={() => {
        const { chat_id } = asked!.message;
        remove.mutate(chat_id);
        if (working?.message.chat_id === chat_id) stopWorking();
        close();
      }}
      onClose={close}
    />
  {/if}
</div>
