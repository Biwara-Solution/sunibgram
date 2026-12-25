import { createMutation } from '@tanstack/svelte-query';
import { markRead } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';

export function useMarkRead() {
  return createMutation(() => ({
    mutationFn: ({ roomId, chatId }: { roomId: number; chatId: number }) => markRead(roomId, chatId, auth.token!),
  }));
}
