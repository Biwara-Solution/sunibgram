import { createQuery } from '@tanstack/svelte-query';
import { getGroupMembers, type GroupMember } from '#lib/services/chat.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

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
