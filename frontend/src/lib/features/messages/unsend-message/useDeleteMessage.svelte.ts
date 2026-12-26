import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { unsendMessage } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { emptyMessage, messagesKey, stopLoadingMessages } from '#lib/features/messages/chatCache.ts';

export function useDeleteMessage(roomId: () => number) {
  const queryClient = useQueryClient();
  const mutation = createMutation(() => ({
    mutationFn: (chatId: number) => unsendMessage(chatId, auth.token!),
    onMutate: async (chatId) => {
      const wasLoading = await stopLoadingMessages(queryClient, roomId());
      emptyMessage(queryClient, roomId(), chatId);
      return wasLoading;
    },
    onError: (error, chatId) => toastError(error, "Couldn't delete the message.", () => mutation.mutate(chatId)),
    onSettled: (_data, error, _vars, wasLoading) => {
      if (error || wasLoading) void queryClient.invalidateQueries({ queryKey: messagesKey(roomId()) });
    },
  }));
  return mutation;
}
