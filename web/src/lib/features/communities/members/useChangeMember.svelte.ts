import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { CommunityRole } from '#lib/features/communities/community.ts';
import { refresh } from '#lib/features/communities/refresh.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { removeCommunityMember, setCommunityRole } from './api.ts';

/** Gives a member another role, or removes them when there is no role. */
export function useChangeMember(id: () => number) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ userId, role }: { userId: number; role?: CommunityRole }) =>
      role ? setCommunityRole(id(), userId, role, auth.token!) : removeCommunityMember(id(), userId, auth.token!),
    onSuccess: () => refresh(queryClient, id()),
  }));
}
