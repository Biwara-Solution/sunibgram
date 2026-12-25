import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { errorText } from '#lib/platform/errors/errorText.ts';
import { sendMessage, type OutgoingMessage } from './api.ts';
import type { ChatMessage } from '#lib/features/messages/room.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { chat } from '#lib/features/messages/chat.svelte.ts';
import { addMessage, loadAgain, messagesKey, roomKey, roomsKey } from '#lib/features/messages/chatCache.ts';

let lastId = 0;

/** Takes a message that failed or arrived out of the waiting ones. */
export function discardOutgoing(message: ChatMessage) {
  chat.outgoing = chat.outgoing.filter((m) => m.chat_id !== message.chat_id);
  message.media.forEach((m) => URL.revokeObjectURL(m.url));
}

type Draft = Partial<Pick<OutgoingMessage, 'message' | 'gif_url' | 'reply_to' | 'media' | 'files'>>;

/** The message is on screen at once. One that fails stays there, so nothing that was written gets lost. */
export function useSendMessage(roomId: () => number) {
  const queryClient = useQueryClient();
  const mutation = createMutation(() => ({
    // One after the other, so they arrive in the order they were written.
    scope: { id: `chat-${roomId()}` },
    mutationFn: (m: OutgoingMessage) =>
      sendMessage(m.room_id, m.message, m.files, auth.token!, m.gif_url, m.reply_to?.chat_id, m.key),
    onMutate: (m) => {
      chat.outgoing = [{ ...m, problem: undefined }, ...chat.outgoing.filter((o) => o.chat_id !== m.chat_id)];
    },
    onSuccess: (sent, m) => {
      discardOutgoing(m);
      if ('sender' in sent) addMessage(queryClient, sent);
      else void loadAgain(queryClient, messagesKey(m.room_id));
    },
    onError: (error, m) => {
      const problem = errorText(error, 'Not sent.');
      chat.outgoing = chat.outgoing.map((o) => (o.chat_id === m.chat_id ? { ...o, problem } : o));
      // Maybe a block or a removal is the reason. Then the conversation has to say so.
      void queryClient.invalidateQueries({ queryKey: roomKey(m.room_id) });
      void queryClient.invalidateQueries({ queryKey: roomsKey });
    },
  }));
  const send = (draft: Draft) => {
    const { id, username } = auth.user!;
    mutation.mutate({
      chat_id: --lastId,
      key: crypto.randomUUID?.(), // missing on a page without https
      room_id: roomId(),
      sender: { id, username },
      message: null,
      media: [],
      files: [],
      deleted_at: null,
      // The way the server writes times.
       
      created_at: new Date(Date.now() + 7 * 3_600_000).toISOString().slice(0, 16).replace('T', ' '),
      ...draft,
    });
  };
  return {
    send,
    get sendAgain() {
      return mutation.mutate;
    },
  };
}
