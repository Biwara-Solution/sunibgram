import type { ChatRoomsResponse, UnreadRooms, ChatRoom } from '#lib/features/messages/room.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery } from '#lib/platform/lists/cursor.ts';

export function getMyRooms(token: string, cursor?: string): Promise<ChatRoomsResponse> {
  return api.get<ChatRoomsResponse>(`/api/chats/rooms${cursorQuery({ cursor, limit: 30 })}`, token);
}

export function getUnreadRooms(token: string): Promise<UnreadRooms> {
  return api.get<UnreadRooms>('/api/chats/unread', token);
}

export function getRoom(roomId: number, token: string): Promise<ChatRoom> {
  return api.get<ChatRoom>(`/api/chats/rooms/${roomId}`, token);
}
