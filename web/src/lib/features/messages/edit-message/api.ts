import { api } from '#lib/platform/api/api.ts';

export async function editMessage(chatId: number, message: string, token: string): Promise<void> {
  await api.patch<unknown>(`/api/chats/messages/${chatId}`, { message }, token);
}
