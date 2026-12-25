import type { InfiniteData, QueryClient, QueryKey } from '@tanstack/svelte-query';
import type {
  ChatMessage,
  ChatMessagesResponse,
  ChatReactionSummary,
  ChatRoom,
  ChatRoomsResponse,
  UnreadRooms,
} from './room.ts';

type Pages<T> = InfiniteData<T, string | undefined>;

export const roomsKey = ['chat', 'rooms', 'list'] as const;
export const unreadKey = ['chat', 'unread'] as const;
export const roomKey = (roomId: number | null) => ['chat', 'room', roomId] as const;
export const messagesKey = (roomId: number | null) => ['chat', 'messages', roomId] as const;

/** Loads it again. An answer that is on its way can be older than what just happened, also the very first one. */
export async function loadAgain(queryClient: QueryClient, queryKey: QueryKey) {
  await queryClient.cancelQueries({ queryKey });
  await queryClient.invalidateQueries({ queryKey });
}

function loadAgainIfLoading(queryClient: QueryClient, queryKey: QueryKey) {
  if (queryClient.isFetching({ queryKey })) void loadAgain(queryClient, queryKey);
}

/** Before a change of the reader: an answer that is on its way does not know it. Says if there was one. */
export async function stopLoadingMessages(queryClient: QueryClient, roomId: number): Promise<boolean> {
  const queryKey = messagesKey(roomId);
  const wasLoading = queryClient.isFetching({ queryKey }) > 0;
  await queryClient.cancelQueries({ queryKey });
  return wasLoading;
}

/** Every change to the loaded rooms. They become one page, so rooms can move between pages. */
export function updateRooms(queryClient: QueryClient, change: (rooms: ChatRoom[]) => ChatRoom[]) {
  loadAgainIfLoading(queryClient, roomsKey);
  queryClient.setQueryData<Pages<ChatRoomsResponse>>(roomsKey, (old) => {
    if (!old) return old;
    const rooms = change(old.pages.flatMap((page) => page.data));
    return { pages: [{ data: rooms, meta: old.pages[old.pages.length - 1].meta }], pageParams: [undefined] };
  });
}

export function updateRoom(queryClient: QueryClient, roomId: number, change: (room: ChatRoom) => ChatRoom) {
  updateRooms(queryClient, (rooms) => rooms.map((room) => (room.room_id === roomId ? change(room) : room)));
  queryClient.setQueryData<ChatRoom>(roomKey(roomId), (room) => room && change(room));
}

/** Keeps the Messages badge right. A room that is read also loses its own count. */
export function setRoomUnread(queryClient: QueryClient, roomId: number, unread: boolean) {
  loadAgainIfLoading(queryClient, unreadKey);
  queryClient.setQueryData<UnreadRooms>(unreadKey, (old) => {
    if (!old || old.unread.includes(roomId) === unread) return old;
    return { ...old, unread: unread ? [...old.unread, roomId] : old.unread.filter((id) => id !== roomId) };
  });
  if (!unread) updateRoom(queryClient, roomId, (room) => ({ ...room, unread_count: 0 }));
}

function changePages(
  queryClient: QueryClient,
  roomId: number,
  change: (page: ChatMessagesResponse, index: number) => ChatMessagesResponse
) {
  queryClient.setQueryData<Pages<ChatMessagesResponse>>(messagesKey(roomId), (old) =>
    old ? { ...old, pages: old.pages.map(change) } : old
  );
}

export function updateMessage(
  queryClient: QueryClient,
  roomId: number,
  chatId: number,
  change: (message: ChatMessage) => ChatMessage
) {
  changePages(queryClient, roomId, (page) => ({
    ...page,
    data: page.data.map((message) => (message.chat_id === chatId ? change(message) : message)),
  }));
}

export function getMessages(queryClient: QueryClient, roomId: number): ChatMessage[] {
  const cached = queryClient.getQueryData<Pages<ChatMessagesResponse>>(messagesKey(roomId));
  return cached?.pages.flatMap((page) => page.data) ?? [];
}

export function addMessage(queryClient: QueryClient, message: ChatMessage) {
  loadAgainIfLoading(queryClient, messagesKey(message.room_id));
  if (getMessages(queryClient, message.room_id).some((m) => m.chat_id === message.chat_id)) return;
  // Newest first by number. A photo gets its number before the upload ends, so it can arrive after newer ones.
  changePages(queryClient, message.room_id, (page, index) => {
    if (index !== 0) return page;
    const older = page.data.findIndex((m) => m.chat_id < message.chat_id);
    return { ...page, data: page.data.toSpliced(older < 0 ? page.data.length : older, 0, message) };
  });
}

/** The message becomes "Message deleted", also where it was answered. */
export function emptyMessage(queryClient: QueryClient, roomId: number, chatId: number) {
  const empty = { message: null, gif_url: null };
  changePages(queryClient, roomId, (page) => ({
    ...page,
    data: page.data.map((m) => {
      if (m.chat_id === chatId) {
        return { ...m, ...empty, deleted_at: m.created_at, media: [], reactions: [], reply_to: null, shared_thread: null };
      }
      return m.reply_to?.chat_id === chatId ? { ...m, reply_to: { ...m.reply_to, ...empty, deleted: true } } : m;
    }),
  }));
}

export function setReadUpTo(queryClient: QueryClient, roomId: number, chatId: number, readAt?: string) {
  // Two read events can arrive in the wrong order, and a read position never goes back.
  changePages(queryClient, roomId, (page) =>
    chatId < (page.meta.read_up_to ?? 0)
      ? page
      : { ...page, meta: { ...page.meta, read_up_to: chatId, read_at: readAt ?? page.meta.read_at } }
  );
}

export function withReaction(message: ChatMessage, emoji: string, userId: number): ChatMessage {
  const reactions = message.reactions ?? [];
  const existing = reactions.find((r) => r.emoji === emoji);
  if (existing?.user_ids.includes(userId)) return message;
  return {
    ...message,
    reactions: existing
      ? reactions.map((r) =>
          r === existing ? { ...r, count: r.count + 1, user_ids: [...r.user_ids, userId] } : r
        )
      : [...reactions, { emoji, count: 1, user_ids: [userId] }],
  };
}

export function withoutReaction(message: ChatMessage, emoji: string, userId: number): ChatMessage {
  const reactions: ChatReactionSummary[] = (message.reactions ?? [])
    .map((r) =>
      r.emoji === emoji && r.user_ids.includes(userId)
        ? { ...r, count: r.count - 1, user_ids: r.user_ids.filter((id) => id !== userId) }
        : r
    )
    .filter((r) => r.count > 0);
  return { ...message, reactions };
}
