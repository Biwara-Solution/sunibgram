'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { unsendMessage } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { messagesKey, updateMessage } from './chatCache';

export function useDeleteMessage(roomId: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (chatId: number) => unsendMessage(chatId, token!),
    onMutate: async (chatId) => {
      await queryClient.cancelQueries({ queryKey: messagesKey(roomId) });
      updateMessage(queryClient, roomId, chatId, (m) => ({ ...m, deleted_at: new Date().toISOString() }));
    },
    onError: () => {
      void queryClient.invalidateQueries({ queryKey: messagesKey(roomId) });
    },
  });
}
