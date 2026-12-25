import { createInfiniteQuery, createQuery } from '@tanstack/svelte-query';
import { getMyRooms, getRoom } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { roomKey, roomsKey } from '#lib/features/messages/chatCache.ts';

export function useChatRooms() {
  return createInfiniteQuery(() => ({
    queryKey: roomsKey,
    queryFn: ({ pageParam }) => getMyRooms(auth.token!, pageParam),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (lastPage) => lastPage.meta.next_cursor,
    // A room that moves up between two pages can be on both.
     
    select: (data) => [...new Map(data.pages.flatMap((p) => p.data).map((r) => [r.room_id, r])).values()],
    enabled: !!auth.token,
    staleTime: 30_000,
  }));
}

/** The open room. It is loaded on its own when it is further down than the loaded list. */
export function useChatRoom(roomId: () => number) {
  const chatRoomsResult = useChatRooms();
  const { data: rooms, isError } = $derived(chatRoomsResult);
  const listed = $derived(rooms?.find((r) => r.room_id === roomId()));
  const queryResult = createQuery(() => ({
    queryKey: roomKey(roomId()),
    queryFn: () => getRoom(roomId(), auth.token!),
    enabled: !!auth.token && (!!rooms || isError) && !listed,
  }));
  const { data, error, refetch } = $derived(queryResult);
  return {
    get room() {
      return listed ?? data;
    },
    get error() {
      return listed ? null : error;
    },
    get refetch() {
      return refetch;
    },
  };
}
