'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { errorText } from '@/lib/errorText';
import { sendMessage, type ChatMessage, type OutgoingMessage } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { useChatStore } from '@/stores/chatStore';
import { addMessage, roomKey, roomsKey } from './chatCache';

let lastId = 0;

/** Takes a message that failed or arrived out of the waiting ones. */
export function discardOutgoing(message: ChatMessage) {
  useChatStore.getState().setOutgoing((all) => all.filter((m) => m.chat_id !== message.chat_id));
  message.media.forEach((m) => URL.revokeObjectURL(m.url));
}

type Draft = Partial<Pick<OutgoingMessage, 'message' | 'gif_url' | 'reply_to' | 'media' | 'files'>>;

/** The message is on screen at once. One that fails stays there, so nothing that was written gets lost. */
export function useSendMessage(roomId: number) {
  const queryClient = useQueryClient();

  const { mutate } = useMutation({
    // One after the other, so they arrive in the order they were written.
    scope: { id: `chat-${roomId}` },
    mutationFn: (m: OutgoingMessage) =>
      sendMessage(roomId, m.message, m.files, useAuthStore.getState().token!, m.gif_url, m.reply_to?.chat_id, m.key),
    onMutate: (m) => {
      useChatStore
        .getState()
        .setOutgoing((all) => [{ ...m, problem: undefined }, ...all.filter((o) => o.chat_id !== m.chat_id)]);
    },
    onSuccess: (sent, m) => {
      discardOutgoing(m);
      addMessage(queryClient, sent);
    },
    onError: (error, m) => {
      const problem = errorText(error, 'Not sent.');
      useChatStore
        .getState()
        .setOutgoing((all) => all.map((o) => (o.chat_id === m.chat_id ? { ...o, problem } : o)));
      // Maybe a block or a removal is the reason. Then the conversation has to say so.
      void queryClient.invalidateQueries({ queryKey: roomKey(roomId) });
      void queryClient.invalidateQueries({ queryKey: roomsKey });
    },
  });

  const send = (draft: Draft) => {
    const { id, username } = useAuthStore.getState().user!;
    mutate({
      chat_id: --lastId,
      key: crypto.randomUUID?.(), // missing on a page without https
      room_id: roomId,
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
  return { send, sendAgain: mutate };
}
