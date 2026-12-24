import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import { errorText } from '#lib/errorText.ts';
import { unsendMessage } from '#lib/services/chat.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { emptyMessage, messagesKey } from './chatCache.ts';

export function useDeleteMessage(roomId: () => number) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (chatId: number) => unsendMessage(chatId, auth.token!),
    onMutate: async (chatId) => {
      await queryClient.cancelQueries({ queryKey: messagesKey(roomId()) });
      emptyMessage(queryClient, roomId(), chatId);
    },
    onError: (error) => {
      toast.error(errorText(error, "Couldn't delete the message. Try again."));
      void queryClient.invalidateQueries({ queryKey: messagesKey(roomId()) });
    },
  }));
}
