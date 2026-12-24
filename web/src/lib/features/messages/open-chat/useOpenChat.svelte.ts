import { useQueryClient, createMutation } from '@tanstack/svelte-query';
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
  return createMutation(() => ({
    mutationFn: ({ name, memberIds, description }: CreateGroupVars) =>
      createGroupRoom(name, memberIds, description, auth.token!),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['chat', 'rooms'] });
    },
  }));
}
