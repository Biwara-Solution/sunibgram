'use client';

import { useQuery } from '@tanstack/react-query';
import { getUnreadRooms } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { unreadKey } from './chatCache';

/** The number of chats with unread messages, without muted ones. */
export function useUnreadChats(): number {
  const token = useAuthStore((s) => s.token);
  const { data } = useQuery({
    queryKey: unreadKey,
    queryFn: () => getUnreadRooms(token!),
    enabled: !!token,
    staleTime: Infinity, // live events keep it up to date
  });
  return data ? data.unread.filter((id) => !data.muted.includes(id)).length : 0;
}
