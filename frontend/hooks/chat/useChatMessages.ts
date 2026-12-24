'use client';

import { useInfiniteQuery } from '@tanstack/react-query';
import { getMessages } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { messagesKey } from './chatCache';

/** Messages newest first. The next page holds older ones. */
export function useChatMessages(roomId: number | null) {
  const token = useAuthStore((s) => s.token);

  return useInfiniteQuery({
    queryKey: messagesKey(roomId),
    queryFn: ({ pageParam }) => getMessages(roomId!, token!, pageParam),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (lastPage) => lastPage.meta.next_cursor,
    enabled: !!roomId && !!token,
    staleTime: 10_000,
    // The live connection keeps an open conversation current.
    refetchOnWindowFocus: false,
  });
}
