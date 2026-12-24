import { createMutation } from '@tanstack/svelte-query';
import { markRead } from '#lib/services/chat.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

export function useMarkRead() {
  return createMutation(() => ({
    mutationFn: ({ roomId, chatId }: { roomId: number; chatId: number }) => markRead(roomId, chatId, auth.token!),
  }));
}
