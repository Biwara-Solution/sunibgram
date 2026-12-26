import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { sendOnce } from '#lib/platform/api/sendOnce.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { createPrivateRoom, createGroupRoom } from './api.ts';

export function useCreatePrivateRoom() {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (targetUserId: number) => createPrivateRoom(targetUserId, auth.token!),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['chat', 'rooms'] });
    },
  }));
}

interface CreateGroupVars {
  name: string;
  memberIds: number[];
  description?: string;
}

export function useCreateGroupRoom() {
  const queryClient = useQueryClient();
  const once = sendOnce();
  return createMutation(() => ({
    mutationFn: (group: CreateGroupVars) =>
      once(group, (key) => createGroupRoom(group.name, group.memberIds, group.description, auth.token!, key)),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['chat', 'rooms'] });
    },
  }));
}
