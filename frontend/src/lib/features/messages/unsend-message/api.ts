import { api } from '#lib/platform/api/api.ts';

export async function unsendMessage(chatId: number, token: string): Promise<void> {
  await api.delete<unknown>(`/api/chats/messages/${chatId}`, token);
}
