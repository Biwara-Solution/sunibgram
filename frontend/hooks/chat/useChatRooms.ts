'use client';

import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import { getMyRooms, getRoom } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { roomKey, roomsKey } from './chatCache';

export function useChatRooms() {
  const token = useAuthStore((s) => s.token);

  return useInfiniteQuery({
    queryKey: roomsKey,
    queryFn: ({ pageParam }) => getMyRooms(token!, pageParam),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (lastPage) => lastPage.meta.next_cursor,
    // A room that moves up between two pages can be on both.
    select: (data) => [...new Map(data.pages.flatMap((p) => p.data).map((r) => [r.room_id, r])).values()],
    enabled: !!token,
    staleTime: 30_000,
  });
}

/** The open room. It is loaded on its own when it is further down than the loaded list. */
export function useChatRoom(roomId: number) {
  const token = useAuthStore((s) => s.token);
  const { data: rooms, isError } = useChatRooms();
  const listed = rooms?.find((r) => r.room_id === roomId);
  const { data, error, refetch } = useQuery({
    queryKey: roomKey(roomId),
    queryFn: () => getRoom(roomId, token!),
    enabled: !!token && (!!rooms || isError) && !listed,
  });
  return { room: listed ?? data, error: listed ? null : error, refetch };
}
