import type { FeedAuthor, FeedItemResponse } from '#lib/features/posts/post.ts';
import type { OpenFeed } from '#lib/features/feeds/feed.ts';
import type { Insights } from '#lib/features/insights/insights.ts';
import { ago, DIMAS, inHours, ME, NADIA, RAKA, SARI, say, TANIA, YOGA } from './samplePeople.ts';

type More = Partial<Omit<FeedItemResponse, 'stats'>> & { stats?: Partial<FeedItemResponse['stats']> };

export function post(
  id: number,
  author: FeedAuthor,
  minutes: number,
  content: string,
  more: More = {},
): FeedItemResponse {
  const { stats, ...rest } = more;
  return {
    type: 'thread',
    id,
    parent_id: null,
    root_id: null,
    content,
    author,
    created_at: ago(minutes),
    updated_at: ago(minutes),
    time_ago: minutes < 1 ? 'just now' : minutes < 60 ? `${minutes}m ago` : `${Math.floor(minutes / 60)}h ago`,
    stats: { likes: 0, reposts: 0, bookmarks: 0, comments: 0, shares: 0, ...stats },
    media: [],
    is_liked: false,
    is_bookmarked: false,
    is_reposted: false,
    is_following: true,
    ...rest,
  };
}

const poll = () =>
  post(102, RAKA, 34, say('Where do we eat after the 3 pm class?', 'Habis kelas jam 3 makan di mana?'), {
    stats: { likes: 9, comments: 6 },
    poll: {
      poll_id: 1,
      ends_at: inHours(5),
      total_votes: 41,
      expired: false,
      user_voted_option_id: null,
      options: [
        { option_id: 1, label: say('The canteen', 'Kantin aja'), vote_count: 12, percent: 29 },
        { option_id: 2, label: say('Fried rice at the gate', 'Nasgor depan gerbang'), vote_count: 20, percent: 49 },
        { option_id: 3, label: say('Noodles at my place', 'Mi instan di kos gue'), vote_count: 9, percent: 22 },
      ],
    },
  });

const dayPost = () =>
  post(
    103,
    TANIA,
    45,
    say(
      'I have one spare ticket for the film tonight. I also have a quiz tomorrow, and I regret both.',
      'Ada satu tiket film lebih buat nanti malam. Besok ada kuis juga, dan aku menyesali dua-duanya.',
    ),
    { ends_at: inHours(23) },
  );

export const samplePosts = (): FeedItemResponse[] => [
  post(
    101,
    NADIA,
    12,
    say(
      'We have the study room from 7 tonight. Six seats are left. Bring a charger, the sockets at the window are dead again.',
      'Ruang belajar kita pakai dari jam 7 malam. Sisa enam kursi. Bawa charger sendiri, colokan dekat jendela mati lagi.',
    ),
    {
      community: { id: 21, name: 'Late Library Group' },
      stats: { likes: 14, comments: 4, shares: 2 },
      reason: { kind: 'community' },
    },
  ),
  poll(),
  post(
    104,
    DIMAS,
    70,
    say(
      'First time presenting to forty people today. My slides froze on the title, so I told them the whole project from memory. It went better than the slides.',
      'Tadi pertama kali presentasi di depan empat puluh orang. Slide-nya macet di judul, jadi aku cerita semuanya dari ingatan. Malah lebih bagus daripada slide-nya.',
    ),
    { stats: { likes: 58, comments: 2, reposts: 3 }, reason: { kind: 'faculty' } },
  ),
  dayPost(),
  post(
    105,
    YOGA,
    130,
    say(
      'The court is ours on Saturday morning. Beginners are welcome, we have four spare rackets.',
      'Lapangan sudah kita booking Sabtu pagi. Pemula boleh ikut, ada empat raket cadangan.',
    ),
    {
      stats: { likes: 23, comments: 5, shares: 4 },
      event_id: 'e1',
      event_name: say('Badminton for beginners', 'Badminton untuk pemula'),
    },
  ),
  post(
    106,
    SARI,
    190,
    say(
      'A 7.20 class is fine if you live next to campus. To everyone else: I am sorry.',
      'Kelas 7.20 aman kalau kosnya di sebelah kampus. Buat yang lain, aku turut berduka.',
    ),
    { stats: { likes: 87, comments: 19, reposts: 11 }, is_following: false, reason: { kind: 'popular' } },
  ),
  post(
    107,
    RAKA,
    260,
    say(
      'Lost: a black umbrella with a broken handle, in room 401. It has sentimental value and no other value.',
      'Hilang: payung hitam yang gagangnya patah, di ruang 401. Nilainya cuma kenangan.',
    ),
    { stats: { likes: 31, comments: 7 } },
  ),
];

const FILM = { community: { id: 23, name: 'Friday Film Room' } };
const RACKETS = { community: { id: 22, name: 'Rackets After Class' } };

/** Posts in a community, about an event or of a faculty. The home page does not show them. */
export const sampleInside = (): FeedItemResponse[] => [
  post(
    301,
    TANIA,
    25,
    say(
      'The vote is closed. Tonight is a film from 1962 with subtitles, and I promise it is funny.',
      'Voting ditutup. Malam ini film tahun 1962 pakai takarir, dan aku janji lucu.',
    ),
    { ...FILM, stats: { likes: 17, comments: 3 } },
  ),
  post(
    302,
    SARI,
    60 * 20,
    say(
      'Please suggest something under two hours. Some of us have a last train.',
      'Tolong usul yang di bawah dua jam. Ada yang mengejar KRL terakhir.',
    ),
    { ...FILM, stats: { likes: 26, comments: 8 } },
  ),
  post(
    311,
    YOGA,
    55,
    say(
      'Court 2 is ours on Saturday, 9 to 11. Write your name below if you come, so nobody waits for nobody.',
      'Lapangan 2 buat kita hari Sabtu, jam 9 sampai 11. Tulis nama di bawah kalau ikut, biar nggak saling tunggu.',
    ),
    { ...RACKETS, stats: { likes: 12, comments: 9 } },
  ),
  post(
    312,
    NADIA,
    60 * 26,
    say('Whoever took my racket: it has a pink grip and I am faster than you.', 'Yang bawa raketku: gagangnya pink, dan lariku lebih cepat.'),
    { ...RACKETS, stats: { likes: 21, comments: 4 } },
  ),
  post(
    313,
    DIMAS,
    60 * 5,
    say(
      'The quiet corner on floor 3 is free until 9. Two sockets, both alive.',
      'Pojok sepi di lantai 3 kosong sampai jam 9. Dua colokan, dua-duanya hidup.',
    ),
    { community: { id: 21, name: 'Late Library Group' }, stats: { likes: 19, comments: 3 } },
  ),
  post(
    321,
    NADIA,
    18,
    say(
      'The algorithms quiz moved to Thursday. Tell the friend who never reads the group.',
      'Kuis algoritma pindah ke Kamis. Kabari temanmu yang nggak pernah baca grup.',
    ),
    { stats: { likes: 42, comments: 6, reposts: 9 } },
  ),
  post(
    322,
    NADIA,
    60 * 6,
    say(
      'I drew every sorting method on one page. Take a photo of it at the lab, it hangs next to the door.',
      'Semua metode sorting aku gambar di satu halaman. Foto saja di lab, ditempel dekat pintu.',
    ),
    { stats: { likes: 64, comments: 11 }, is_bookmarked: true },
  ),
  post(
    331,
    YOGA,
    60 * 3,
    say(
      'We have four spare rackets. Bring shoes that do not leave marks, the hall is strict about it.',
      'Ada empat raket cadangan. Pakai sepatu yang nggak meninggalkan bekas, gedungnya galak soal itu.',
    ),
    {
      event_id: 'e1',
      event_name: say('Badminton for beginners', 'Badminton untuk pemula'),
      stats: { likes: 8, comments: 2 },
    },
  ),
  post(341, ME, 60 * 48, say('Is the printer on floor 5 working today?', 'Printer lantai 5 hari ini nyala nggak?'), {
    stats: { likes: 9, comments: 5 },
  }),
  post(342, ME, 60 * 96, say('Who takes the 6 am train from Bogor?', 'Siapa yang naik KRL jam 6 pagi dari Bogor?'), {
    stats: { likes: 16, comments: 8 },
  }),
];

export const sampleFeeds = (): OpenFeed[] => [
  {
    id: 41,
    owner_id: ME.id,
    owner_name: ME.username,
    name: say('Film and food', 'Film dan makan'),
    topics: ['film', say('eat', 'makan')],
    is_public: false,
    added: false,
    people_count: 0,
    people: [],
  },
  {
    id: 42,
    owner_id: RAKA.id,
    owner_name: RAKA.username,
    name: say('Design work', 'Karya desain'),
    topics: ['portfolio'],
    is_public: true,
    added: true,
    people_count: 1,
    people: [{ user_id: RAKA.id, username: RAKA.username }],
  },
];

const reply = (id: number, author: FeedAuthor, minutes: number, content: string, likes: number) =>
  post(id, author, minutes, content, { parent_id: 104, root_id: 104, stats: { likes } });

export const sampleReplies = () => [
  reply(
    201,
    NADIA,
    52,
    say(
      'Telling it from memory is the harder version. Well done.',
      'Cerita dari ingatan itu justru lebih susah. Keren.',
    ),
    12,
  ),
  reply(
    202,
    RAKA,
    41,
    say(
      'Which class was it? I am next week and I feel sick already.',
      'Itu kelas apa? Aku minggu depan dan sekarang sudah mulas.',
    ),
    5,
  ),
];

const INSIGHTS: Record<number, [views: number, before: number, repliers: number, likes: number, reposts: number, new_: number]> = {
  7: [412, 368, 11, 46, 3, 4],
  30: [1684, 1390, 38, 171, 12, 15],
  90: [4310, 3925, 96, 455, 31, 37],
};

export function sampleInsights(days: number): Insights {
  const [views, views_before, repliers, likes, reposts, new_followers] = INSIGHTS[days] ?? INSIGHTS[30];
  const part = (of: number) => Math.round(views * of);
  const places = { following: part(0.24), profile: part(0.08), search: part(0.05), faculty: part(0.13) };
  return {
    has_posts: true,
    views,
    views_before,
    counted_since: null,
    places: { ...places, for_you: views - Object.values(places).reduce((a, b) => a + b) },
    most_viewed: [
      {
        id: 108,
        content: say('Is the printer on floor 5 working today?', 'Printer lantai 5 hari ini nyala nggak?'),
        created_at: ago(60 * 24 * 2),
        views: part(0.31),
      },
      {
        id: 109,
        content: say('Who takes the 6 am train from Bogor?', 'Siapa yang naik KRL jam 6 pagi dari Bogor?'),
        created_at: ago(60 * 24 * 4),
        views: part(0.22),
      },
    ],
    repliers,
    likes,
    reposts,
    new_followers,
  };
}

