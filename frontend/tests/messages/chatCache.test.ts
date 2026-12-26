import assert from 'node:assert/strict';
import { InfiniteQueryObserver, QueryClient } from '@tanstack/svelte-query';
import { test, vi } from 'vitest';
import {
  addMessage,
  emptyMessage,
  getMessages,
  messagesKey,
  roomsKey,
  setReadUpTo,
  setRoomUnread,
  stopLoadingMessages,
  unreadKey,
  updateRooms,
  withoutReaction,
  withReaction,
} from '#lib/features/messages/chatCache.ts';
import type { ChatMessage, ChatMessagesResponse, ChatRoom } from '#lib/features/messages/room.ts';

const ROOM = 7;
const message = (chat_id: number, more: Partial<ChatMessage> = {}) =>
  ({ chat_id, room_id: ROOM, sender: { id: 1, username: 'a' }, message: `m${chat_id}`, media: [], created_at: '2026-01-01 10:00', ...more }) as ChatMessage;
const page = (...data: ChatMessage[]) => ({ data, meta: {} }) as ChatMessagesResponse;
const ids = (client: QueryClient) => getMessages(client, ROOM).map((m) => m.chat_id);

/** A client with an open conversation. The server answers when the test says so. */
function openRoom(before?: ChatMessagesResponse) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  if (before) client.setQueryData(messagesKey(ROOM), { pages: [before], pageParams: [undefined] });
  const answers: ((page: ChatMessagesResponse) => void)[] = [];
  const observer = new InfiniteQueryObserver(client, {
    queryKey: messagesKey(ROOM),
    queryFn: () => new Promise<ChatMessagesResponse>((resolve) => answers.push(resolve)),
    initialPageParam: undefined,
    getNextPageParam: () => undefined,
  });
  return { client, answers, close: observer.subscribe(() => {}) };
}

test('a message that arrives during the first load is there afterwards', async () => {
  const { client, answers, close } = openRoom();
  assert.equal(answers.length, 1);
  addMessage(client, message(2));
  await vi.waitFor(() => assert.equal(answers.length, 2, 'it asks again'));
  answers[0](page(message(1)));
  answers[1](page(message(2), message(1)));
  await vi.waitFor(() => assert.deepEqual(ids(client), [2, 1]));
  close();
});

test('a message that arrives while the list loads again stays', async () => {
  const { client, answers, close } = openRoom(page(message(1)));
  assert.equal(answers.length, 1, 'the old list is loaded again');
  addMessage(client, message(2));
  assert.deepEqual(ids(client), [2, 1], 'at once');
  await vi.waitFor(() => assert.equal(answers.length, 2));
  answers[0](page(message(1)));
  await new Promise((resolve) => setTimeout(resolve, 5));
  assert.deepEqual(ids(client), [2, 1], 'the older answer is not used');
  close();
});

test('a change of the reader stops an older answer, and says so', async () => {
  const { client, answers, close } = openRoom(page(message(1)));
  assert.equal(await stopLoadingMessages(client, ROOM), true);
  answers[0](page());
  await new Promise((resolve) => setTimeout(resolve, 5));
  assert.deepEqual(ids(client), [1]);
  assert.equal(await stopLoadingMessages(client, ROOM), false);
  close();
});

function filled(...data: ChatMessage[]) {
  const client = new QueryClient();
  client.setQueryData(messagesKey(ROOM), { pages: [page(...data)], pageParams: [undefined] });
  return client;
}

test('a message has its place by its number, and is there once', () => {
  const client = filled(message(5), message(1));
  addMessage(client, message(3));
  addMessage(client, message(3));
  assert.deepEqual(ids(client), [5, 3, 1]);
});

test('a deleted message is also empty where it was answered', () => {
  const client = filled(message(2, { reply_to: { chat_id: 1, message: 'm1' } as ChatMessage['reply_to'] }), message(1));
  emptyMessage(client, ROOM, 1);
  const [answer, gone] = getMessages(client, ROOM);
  assert.equal(gone.message, null);
  assert.ok(gone.deleted_at);
  assert.equal(answer.reply_to!.message, null);
  assert.equal(answer.message, 'm2');
});

test('a read position never goes back', () => {
  const client = filled(message(1));
  const readUpTo = () =>
    client.getQueryData<{ pages: ChatMessagesResponse[] }>(messagesKey(ROOM))!.pages[0].meta.read_up_to;
  setReadUpTo(client, ROOM, 9);
  setReadUpTo(client, ROOM, 4);
  assert.equal(readUpTo(), 9);
});

test('a room that is read loses its count, and the badge its room', () => {
  const client = new QueryClient();
  const room = (room_id: number) => ({ room_id, unread_count: 2 }) as ChatRoom;
  client.setQueryData(roomsKey, { pages: [{ data: [room(1), room(2)], meta: {} }], pageParams: [undefined] });
  client.setQueryData(unreadKey, { unread: [1, 2] });
  setRoomUnread(client, 1, false);
  assert.deepEqual(client.getQueryData<{ unread: number[] }>(unreadKey)!.unread, [2]);
  let counts: number[] = [];
  updateRooms(client, (rooms) => {
    counts = rooms.map((r) => r.unread_count);
    return rooms;
  });
  assert.deepEqual(counts, [0, 2]);
});

test('a reaction counts a person once, and goes away with the last one', () => {
  const one = withReaction(message(1), '👍', 5);
  assert.equal(withReaction(one, '👍', 5), one);
  const two = withReaction(one, '👍', 6);
  assert.deepEqual(two.reactions, [{ emoji: '👍', count: 2, user_ids: [5, 6] }]);
  assert.deepEqual(withoutReaction(withoutReaction(two, '👍', 5), '👍', 6).reactions, []);
});
