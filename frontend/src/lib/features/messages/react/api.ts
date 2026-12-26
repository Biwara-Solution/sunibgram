import { api } from '#lib/platform/api/api.ts';

export async function addReaction(chatId: number, emoji: string, token: string): Promise<void> {
  await api.post<unknown>(`/api/chats/messages/${chatId}/reactions`, { emoji }, token);
}

export async function removeReaction(chatId: number, emoji: string, token: string): Promise<void> {
  await api.delete<unknown>(
    `/api/chats/messages/${chatId}/reactions/${encodeURIComponent(emoji)}`,
    token
  );
}
