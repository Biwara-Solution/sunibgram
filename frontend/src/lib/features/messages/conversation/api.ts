import type { ChatMessagesResponse } from '#lib/features/messages/room.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery } from '#lib/platform/lists/cursor.ts';

export function getMessages(roomId: number, token: string, cursor?: string): Promise<ChatMessagesResponse> {
  return api.get<ChatMessagesResponse>(
    `/api/chats/rooms/${roomId}/messages${cursorQuery({ cursor, limit: 40 })}`,
    token
  );
}
