import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { unsendMessage } from '#lib/services/chat.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { toastError } from '#lib/toastError.ts';
import { emptyMessage, messagesKey } from './chatCache.ts';

export function useDeleteMessage(roomId: () => number) {
  const queryClient = useQueryClient();
  const mutation = createMutation(() => ({
    mutationFn: (chatId: number) => unsendMessage(chatId, auth.token!),
    onMutate: async (chatId) => {
      await queryClient.cancelQueries({ queryKey: messagesKey(roomId()) });
      emptyMessage(queryClient, roomId(), chatId);
    },
    onError: (error, chatId) => {
      toastError(error, "Couldn't delete the message.", () => mutation.mutate(chatId));
      void queryClient.invalidateQueries({ queryKey: messagesKey(roomId()) });
    },
  }));
  return mutation;
}
