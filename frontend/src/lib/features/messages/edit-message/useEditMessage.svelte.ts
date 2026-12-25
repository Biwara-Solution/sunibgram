import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { editMessage } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { messagesKey, updateMessage } from '#lib/features/messages/chatCache.ts';

interface EditVars {
  chatId: number;
  message: string;
}

export function useEditMessage(roomId: () => number) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ chatId, message }: EditVars) => editMessage(chatId, message, auth.token!),
    onMutate: async ({ chatId, message }) => {
      await queryClient.cancelQueries({ queryKey: messagesKey(roomId()) });
      updateMessage(queryClient, roomId(), chatId, (m) => ({ ...m, message, is_edited: true }));
    },
    onError: () => {
      void queryClient.invalidateQueries({ queryKey: messagesKey(roomId()) });
    },
  }));
}
