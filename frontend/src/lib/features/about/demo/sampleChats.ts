import type { ActivityItem } from '#lib/features/activity/list-activity/notifications.ts';
import type { ChatMessage, ChatRoom } from '#lib/features/messages/room.ts';
import type { FeedAuthor } from '#lib/features/posts/post.ts';
import { ago, DIMAS, ME, NADIA, RAKA, SARI, say, TANIA, YOGA } from './samplePeople.ts';

export const message = (
  chat_id: number,
  room_id: number,
  sender: FeedAuthor,
  minutes: number,
  text: string | null,
  more: Partial<ChatMessage> = {},
): ChatMessage => ({
  chat_id,
  room_id,
  sender: { id: sender.id, username: sender.username },
  message: text,
  media: [],
  reactions: [],
  deleted_at: null,
  created_at: ago(minutes),
  ...more,
});

/** Oldest first. */
export const sampleMessages = (): ChatMessage[] => [
  message(1, 31, ME, 60 * 26, say('Did you finish the essay?', 'Esainya sudah selesai?')),
  message(
    2,
    31,
    TANIA,
    60 * 25,
    say('I finished an essay. Not sure it was the right one.', 'Ada esai yang selesai. Nggak yakin itu yang diminta.'),
  ),
  message(
    3,
    31,
    TANIA,
    40,
    say('Do you like old films? I have a spare ticket', 'Suka film lama nggak? Aku punya tiket lebih'),
  ),
  message(
    4,
    32,
    DIMAS,
    95,
    say('I moved the database, please pull before you push', 'Database-nya aku pindah, pull dulu sebelum push ya'),
  ),
  message(5, 32, NADIA, 90, say('Too late, but thank you', 'Telat, tapi makasih')),
  message(7, 32, ME, 12, say('The demo is on Teusday at 10', 'Demonya hari Sleasa jam 10')),
  message(8, 32, NADIA, 9, say('I tested it twice. It works if nobody breathes.', 'Sudah aku tes dua kali. Jalan, asal nggak ada yang napas.'), {
    reactions: [{ emoji: '\u{1F602}', count: 1, user_ids: [DIMAS.id] }],
  }),
  message(6, 33, YOGA, 60 * 5, say('See you Saturday, bring water', 'Sampai ketemu Sabtu, bawa minum')),
];

export const room = (room_id: number, other: FeedAuthor | string, unread_count = 0, member_count = 3): ChatRoom => {
  const last = sampleMessages().findLast((m) => m.room_id === room_id);
  const isGroup = typeof other === 'string';
  return {
    room_id,
    name: isGroup ? other : null,
    description: null,
    avatar_url: null,
    type: isGroup ? 'group' : 'private',
    member_count: isGroup ? member_count : 2,
    is_muted: false,
    unread_count,
    is_owner: false,
    other_user: isGroup
      ? null
      : {
          user_id: other.id,
          username: other.username,
          name: other.name,
          faculty_name: other.faculty!.faculty_name,
        },
    last_message: last && {
      chat_id: last.chat_id,
      sender_id: last.sender.id,
      sender_username: last.sender.username,
      message: last.message,
      created_at: last.created_at,
    },
    created_at: ago(60 * 24 * 20),
    updated_at: last?.created_at ?? ago(0),
  };
};

export const sampleRooms = () => [
  room(31, TANIA, 1),
  room(32, say('Database project', 'Proyek basis data')),
  room(33, YOGA),
];

const activity = (
  id: number,
  type: ActivityItem['type'],
  actor: FeedAuthor,
  minutes: number,
  more: Partial<ActivityItem>,
) => ({
  id,
  type,
  reference_id: 108,
  created_at: ago(minutes),
  is_new: minutes < 60,
  actor: { user_id: actor.id, username: actor.username, avatar_url: '', is_private: false, is_following: true },
  others: 0,
  ...more,
});

export function sampleActivity(): ActivityItem[] {
  const mine = say('Is the printer on floor 5 working today?', 'Printer lantai 5 hari ini nyala nggak?');
  return [
    activity(1, 'comment', DIMAS, 6, {
      text: say('It works. It is also out of paper.', 'Nyala. Kertasnya juga habis.'),
    }),
    activity(2, 'like', NADIA, 18, { text: mine, others: 4 }),
    activity(3, 'follow', SARI, 75, {}),
    activity(4, 'community_accepted', YOGA, 60 * 20, { title: 'Rackets After Class', reference_id: 22 }),
    activity(5, 'repost', RAKA, 60 * 22, { text: mine }),
  ];
}
