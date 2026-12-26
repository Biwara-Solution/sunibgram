import { api } from '#lib/platform/api/api.ts';

export function createPrivateRoom(
  targetUserId: number,
  token: string
): Promise<{ room_id: number }> {
  return api.post<{ room_id: number }>(
    '/api/chats/rooms/private',
    { target_user_id: targetUserId },
    token
  );
}

export function createGroupRoom(
  name: string,
  memberIds: number[],
  description: string | undefined,
  token: string,
  key?: string
): Promise<{ room_id: number }> {
  return api.post<{ room_id: number }>(
    '/api/chats/rooms/group',
    { name, member_ids: memberIds, description },
    token,
    false,
    key
  );
}
