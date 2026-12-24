'use client';

import { useMutation } from '@tanstack/react-query';
import { markRead } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';

export function useMarkRead() {
  const token = useAuthStore((s) => s.token);
  return useMutation({
    mutationFn: ({ roomId, chatId }: { roomId: number; chatId: number }) => markRead(roomId, chatId, token!),
  });
}
