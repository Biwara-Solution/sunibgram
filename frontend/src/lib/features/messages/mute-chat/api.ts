import { api } from '#lib/platform/api/api.ts';

export async function toggleMuteRoom(roomId: number, token: string): Promise<{ is_muted: boolean }> {
  return api.post<{ is_muted: boolean }>(`/api/chats/rooms/${roomId}/mute`, {}, token);
}
