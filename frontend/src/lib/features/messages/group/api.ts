import type { GroupMember } from '#lib/features/messages/room.ts';
import { api } from '#lib/platform/api/api.ts';

export async function updateGroupRoom(
  roomId: number,
  name: string,
  description: string | undefined,
  avatar: File | null,
  token: string
): Promise<void> {
  const form = new FormData();
  form.append('name', name);
  if (description) form.append('description', description);
  if (avatar) form.append('avatar', avatar);
  await api.patch<unknown>(`/api/chats/rooms/${roomId}`, form, token);
}

export function getGroupMembers(roomId: number, token: string): Promise<{ data: GroupMember[] }> {
  return api.get<{ data: GroupMember[] }>(`/api/chats/rooms/${roomId}/members`, token);
}

export async function addGroupMembers(roomId: number, userIds: number[], token: string): Promise<void> {
  await api.post<unknown>(`/api/chats/rooms/${roomId}/members`, { user_ids: userIds }, token);
}

export async function removeGroupMember(roomId: number, userId: number, token: string): Promise<void> {
  await api.delete<unknown>(`/api/chats/rooms/${roomId}/members/${userId}`, token);
}

export async function deleteGroup(roomId: number, token: string): Promise<void> {
  await api.delete<unknown>(`/api/chats/rooms/${roomId}`, token);
}

export async function leaveGroup(roomId: number, token: string): Promise<void> {
  await api.delete<unknown>(`/api/chats/rooms/${roomId}/leave`, token);
}
