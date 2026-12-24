'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { addReaction, removeReaction, type ChatMessage } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { messagesKey, updateMessage, withReaction, withoutReaction } from './chatCache';

function useReaction<Vars extends { chatId: number }>(
  roomId: number,
  send: (vars: Vars, token: string) => Promise<void>,
  change: (message: ChatMessage, vars: Vars, userId: number) => ChatMessage
) {
  const token = useAuthStore((s) => s.token);
  const user = useAuthStore((s) => s.user);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (vars: Vars) => send(vars, token!),
    onMutate: async (vars) => {
      await queryClient.cancelQueries({ queryKey: messagesKey(roomId) });
      updateMessage(queryClient, roomId, vars.chatId, (m) => change(m, vars, user!.id));
    },
    onError: () => {
      toast.error("Couldn't save your reaction. Try again.");
      void queryClient.invalidateQueries({ queryKey: messagesKey(roomId) });
    },
  });
}

export function useAddReaction(roomId: number) {
  return useReaction<{ chatId: number; emoji: string }>(
    roomId,
    ({ chatId, emoji }, token) => addReaction(chatId, emoji, token),
    (message, { emoji }, userId) => withReaction(message, emoji, userId)
  );
}

export function useRemoveReaction(roomId: number) {
  return useReaction<{ chatId: number; emoji: string }>(
    roomId,
    ({ chatId, emoji }, token) => removeReaction(chatId, emoji, token),
    (message, { emoji }, userId) => withoutReaction(message, emoji, userId)
  );
}

export function useSwapReaction(roomId: number) {
  return useReaction<{ chatId: number; oldEmoji: string; newEmoji: string }>(
    roomId,
    async ({ chatId, oldEmoji, newEmoji }, token) => {
      await removeReaction(chatId, oldEmoji, token);
      await addReaction(chatId, newEmoji, token);
    },
    (message, { oldEmoji, newEmoji }, userId) =>
      withReaction(withoutReaction(message, oldEmoji, userId), newEmoji, userId)
  );
}
