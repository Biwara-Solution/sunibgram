'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import {
  createPrivateRoom,
  createGroupRoom,
  updateGroupRoom,
  addGroupMembers,
  leaveGroup,
  removeGroupMember,
  deleteGroup,
} from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { setRoomUnread, updateRooms } from './chatCache';

export function useCreatePrivateRoom() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (targetUserId: number) => createPrivateRoom(targetUserId, token!),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['chat', 'rooms'] });
    },
  });
}

interface CreateGroupVars {
  name: string;
  memberIds: number[];
  description?: string;
}

export function useCreateGroupRoom() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ name, memberIds, description }: CreateGroupVars) =>
      createGroupRoom(name, memberIds, description, token!),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['chat', 'rooms'] });
    },
  });
}

interface UpdateGroupVars {
  name: string;
  description?: string;
  avatar?: File | null;
}

export function useUpdateGroupRoom(roomId: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ name, description, avatar }: UpdateGroupVars) =>
      updateGroupRoom(roomId, name, description, avatar ?? null, token!),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['chat', 'rooms'] });
    },
  });
}

export function useAddGroupMembers(roomId: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (userIds: number[]) => addGroupMembers(roomId, userIds, token!),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['chat', 'rooms'] });
      queryClient.invalidateQueries({ queryKey: ['chat', 'rooms', roomId, 'members'] });
    },
  });
}

export function useRemoveGroupMember(roomId: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (userId: number) => removeGroupMember(roomId, userId, token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['chat', 'rooms'] }),
  });
}

/** Leaves the group, or deletes it for everyone. onDone also runs when the live event closed the window first. */
export function useEndGroup(roomId: number, onDone: (how: 'leave' | 'delete') => void) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (how: 'leave' | 'delete') => (how === 'leave' ? leaveGroup : deleteGroup)(roomId, token!),
    onSuccess: (_, how) => {
      updateRooms(queryClient, (rooms) => rooms.filter((r) => r.room_id !== roomId));
      setRoomUnread(queryClient, roomId, false);
      onDone(how);
    },
  });
}
