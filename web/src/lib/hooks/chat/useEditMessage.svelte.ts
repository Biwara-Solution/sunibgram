import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { editMessage } from '#lib/services/chat.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { messagesKey, updateMessage } from './chatCache.ts';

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
