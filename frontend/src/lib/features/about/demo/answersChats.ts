import type { ChatMessage, GroupMember } from '#lib/features/messages/room.ts';
import type { FeedAuthor } from '#lib/features/posts/post.ts';
import { message, room } from './sampleChats.ts';
import { DIMAS, ME, NADIA, PEOPLE } from './samplePeople.ts';
import { nextId, now, page, type Answer } from './sampleState.ts';

/** A new message in a chat of the samples. */
export function write(
  room_id: number,
  sender: FeedAuthor,
  text: string | null,
  more: Partial<ChatMessage> = {},
): ChatMessage {
  const made = message(nextId(), room_id, sender, 0, text, more);
  now.messages.push(made);
  return made;
}

let groupPeople: number[] = [];
const members = (id: number) =>
  PEOPLE.filter((p) => (id === 32 ? [ME, DIMAS, NADIA] : [ME, ...PEOPLE.filter((q) => groupPeople.includes(q.id))]).includes(p)).map(
    (p): GroupMember => ({
      user_id: p.id,
      username: p.username,
      name: p.name,
      faculty_name: p.faculty!.faculty_name,
      avatar_url: '',
    }),
  );

export const CHAT_ANSWERS: Answer[] = [
  [
    'GET',
    /^chats\/unread$/,
    () => ({ unread: now.rooms.filter((r) => r.unread_count).map((r) => r.room_id), muted: [] }),
  ],
  ['GET', /^chats\/rooms$/, () => page(now.rooms)],
  ['GET', /^chats\/rooms\/(\d+)$/, ({ id }) => now.rooms.find((r) => r.room_id === id)],
  ['GET', /^chats\/rooms\/(\d+)\/members$/, ({ id }) => ({ data: members(id) })],
  [
    'POST',
    /^chats\/rooms\/private$/,
    ({ body }) => {
      const known = now.rooms.find((r) => r.other_user?.user_id === body.target_user_id);
      if (known) return { room_id: known.room_id };
      const made = room(nextId(), PEOPLE.find((p) => p.id === body.target_user_id)!);
      now.rooms.unshift(made);
      return { room_id: made.room_id };
    },
  ],
  [
    'POST',
    /^chats\/rooms\/group$/,
    ({ body }) => {
      groupPeople = body.member_ids as number[];
      const made = { ...room(nextId(), String(body.name), 0, groupPeople.length + 1), is_owner: true };
      now.rooms.unshift(made);
      return { room_id: made.room_id };
    },
  ],
  [
    'GET',
    /^chats\/rooms\/(\d+)\/messages$/,
    ({ id }) => ({ data: now.messages.filter((m) => m.room_id === id).reverse(), meta: { read_up_to: 3 } }),
  ],
  [
    'POST',
    /^chats\/rooms\/(\d+)\/messages$/,
    ({ id, form }) => ({ data: write(id, ME, String(form?.get('message') ?? '')) }),
  ],
  ['POST', /^chats\/messages\/read$/, () => void (now.rooms = now.rooms.map((r) => ({ ...r, unread_count: 0 })))],
  [
    'PATCH',
    /^chats\/messages\/(\d+)$/,
    ({ id, body }) => {
      for (const m of now.messages) if (m.chat_id === id) Object.assign(m, { message: body.message, is_edited: true });
    },
  ],
  ['GET', /^notifications\/new-count$/, () => ({ count: 2 })],
  ['GET', /^notifications$/, () => ({ data: now.activities, meta: { new_since: 1 } })],
];
