import { api } from '#lib/platform/api/api.ts';

export async function markRead(roomId: number, chatId: number, token: string): Promise<void> {
  await api.post<unknown>('/api/chats/messages/read', { room_id: roomId, chat_id: chatId }, token);
}
