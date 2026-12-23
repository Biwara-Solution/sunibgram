'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { editMessage } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { messagesKey, updateMessage } from './chatCache';

interface EditVars {
  chatId: number;
  message: string;
}

export function useEditMessage(roomId: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ chatId, message }: EditVars) => editMessage(chatId, message, token!),
    onMutate: async ({ chatId, message }) => {
      await queryClient.cancelQueries({ queryKey: messagesKey(roomId) });
      updateMessage(queryClient, roomId, chatId, (m) => ({ ...m, message, is_edited: true }));
    },
    onError: () => {
      void queryClient.invalidateQueries({ queryKey: messagesKey(roomId) });
    },
  });
}
