import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { addReaction, removeReaction } from './api.ts';
import type { ChatMessage } from '#lib/features/messages/room.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { messagesKey, stopLoadingMessages, updateMessage, withReaction, withoutReaction } from '#lib/features/messages/chatCache.ts';

function useReaction<Vars extends { chatId: number }>(
  roomId: () => number,
  send: (vars: Vars, token: string) => Promise<void>,
  change: (message: ChatMessage, vars: Vars, userId: number) => ChatMessage,
) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (vars: Vars) => send(vars, auth.token!),
    onMutate: async (vars) => {
      const wasLoading = await stopLoadingMessages(queryClient, roomId());
      updateMessage(queryClient, roomId(), vars.chatId, (m) => change(m, vars, auth.user!.id));
      return wasLoading;
    },
    onError: (error) => toastError(error, "Couldn't save your reaction."),
    onSettled: (_data, error, _vars, wasLoading) => {
      if (error || wasLoading) void queryClient.invalidateQueries({ queryKey: messagesKey(roomId()) });
    },
  }));
}

export function useAddReaction(roomId: () => number) {
  return useReaction<{ chatId: number; emoji: string }>(
    () => roomId(),
    ({ chatId, emoji }, token) => addReaction(chatId, emoji, token),
    (message, { emoji }, userId) => withReaction(message, emoji, userId),
  );
}

export function useRemoveReaction(roomId: () => number) {
  return useReaction<{ chatId: number; emoji: string }>(
    () => roomId(),
    ({ chatId, emoji }, token) => removeReaction(chatId, emoji, token),
    (message, { emoji }, userId) => withoutReaction(message, emoji, userId),
  );
}

export function useSwapReaction(roomId: () => number) {
  return useReaction<{ chatId: number; oldEmoji: string; newEmoji: string }>(
    () => roomId(),
    async ({ chatId, oldEmoji, newEmoji }, token) => {
      await removeReaction(chatId, oldEmoji, token);
      await addReaction(chatId, newEmoji, token);
    },
    (message, { oldEmoji, newEmoji }, userId) =>
      withReaction(withoutReaction(message, oldEmoji, userId), newEmoji, userId),
  );
}
