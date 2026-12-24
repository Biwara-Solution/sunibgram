'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
import { unsendMessage } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { emptyMessage, messagesKey } from './chatCache';

export function useDeleteMessage(roomId: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (chatId: number) => unsendMessage(chatId, token!),
    onMutate: async (chatId) => {
      await queryClient.cancelQueries({ queryKey: messagesKey(roomId) });
      emptyMessage(queryClient, roomId, chatId);
    },
    onError: (error) => {
      toast.error(errorText(error, "Couldn't delete the message. Try again."));
      void queryClient.invalidateQueries({ queryKey: messagesKey(roomId) });
    },
  });
}
