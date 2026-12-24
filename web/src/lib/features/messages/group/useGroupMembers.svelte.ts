import { createQuery } from '@tanstack/svelte-query';
import { getGroupMembers } from './api.ts';
import type { GroupMember } from '#lib/features/messages/room.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';

export function useGroupMembers(roomId: () => number | null) {
  return createQuery<GroupMember[]>(() => ({
    queryKey: ['chat', 'rooms', roomId(), 'members'],
    queryFn: async () => {
      const res = await getGroupMembers(roomId()!, auth.token!);
      return res.data;
    },
    enabled: !!auth.token && !!roomId(),
    staleTime: 30_000,
  }));
}
