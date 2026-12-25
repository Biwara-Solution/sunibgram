import { createQuery } from '@tanstack/svelte-query';
import { getUnreadRooms } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { unreadKey } from '#lib/features/messages/chatCache.ts';

/** The number of chats with unread messages, without muted ones. */
export function useUnreadChats() {
  const queryResult = createQuery(() => ({
    queryKey: unreadKey,
    queryFn: () => getUnreadRooms(auth.token!),
    enabled: !!auth.token,
    staleTime: Infinity, // live events keep it up to date
  }));
  const { data } = $derived(queryResult);
  return {
    get current() {
      return data ? data.unread.filter((id) => !data.muted.includes(id)).length : 0;
    },
  };
}
