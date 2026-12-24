import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { setRoomUnread, updateRooms } from '#lib/features/messages/chatCache.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { updateGroupRoom, addGroupMembers, leaveGroup, removeGroupMember, deleteGroup } from './api.ts';

interface UpdateGroupVars {
  name: string;
  description?: string;
  avatar?: File | null;
}

export function useUpdateGroupRoom(roomId: () => number) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ name, description, avatar }: UpdateGroupVars) =>
      updateGroupRoom(roomId(), name, description, avatar ?? null, auth.token!),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['chat', 'rooms'] });
    },
  }));
}

export function useAddGroupMembers(roomId: () => number) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (userIds: number[]) => addGroupMembers(roomId(), userIds, auth.token!),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['chat', 'rooms'] });
      queryClient.invalidateQueries({ queryKey: ['chat', 'rooms', roomId(), 'members'] });
    },
  }));
}

export function useRemoveGroupMember(roomId: () => number) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (userId: number) => removeGroupMember(roomId(), userId, auth.token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['chat', 'rooms'] }),
  }));
}

/** Leaves the group, or deletes it for everyone. onDone also runs when the live event closed the window first. */
export function useEndGroup(roomId: () => number, onDone: (how: 'leave' | 'delete') => void) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (how: 'leave' | 'delete') => (how === 'leave' ? leaveGroup : deleteGroup)(roomId(), auth.token!),
    onSuccess: (_, how) => {
      updateRooms(queryClient, (rooms) => rooms.filter((r) => r.room_id !== roomId()));
      setRoomUnread(queryClient, roomId(), false);
      onDone(how);
    },
  }));
}
