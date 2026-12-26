import { createInfiniteQuery } from '@tanstack/svelte-query';
import { getMessages } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { messagesKey } from '#lib/features/messages/chatCache.ts';

/** Messages newest first. The next page holds older ones. */
export function useChatMessages(roomId: () => number | null) {
  return createInfiniteQuery(() => ({
    queryKey: messagesKey(roomId()),
    queryFn: ({ pageParam }) => getMessages(roomId()!, auth.token!, pageParam),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (lastPage) => lastPage.meta.next_cursor,
    enabled: !!roomId() && !!auth.token,
    staleTime: 10_000,
    // The live connection keeps an open conversation current.
    refetchOnWindowFocus: false,
  }));
}
