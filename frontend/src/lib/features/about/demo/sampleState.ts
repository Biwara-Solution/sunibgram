import type { Collection } from '#lib/features/collections/collection.ts';
import type { FeedAuthor, FeedItemResponse } from '#lib/features/posts/post.ts';
import { sampleActivity, sampleMessages, sampleRooms } from './sampleChats.ts';
import { ago, DIMAS, NADIA, SARI } from './samplePeople.ts';
import { sampleCommunities, sampleEvents } from './samplePlaces.ts';
import { sampleFeeds, sampleInside, samplePosts, sampleReplies } from './samplePosts.ts';

const asks = (person: FeedAuthor, minutes: number) => ({
  user_id: person.id,
  username: person.username,
  name: person.name,
  avatar_url: '',
  faculty: person.faculty!.faculty_name,
  created_at: ago(minutes),
});

const fresh = () => ({
  posts: samplePosts(),
  /** Posts that the home page does not show: in a community, an event or a faculty. */
  inside: sampleInside(),
  replies: sampleReplies(),
  communities: sampleCommunities(),
  requests: [asks(DIMAS, 14), asks(SARI, 50), asks(NADIA, 60 * 7)],
  events: sampleEvents(),
  rooms: sampleRooms(),
  messages: sampleMessages(),
  activities: sampleActivity(),
  feeds: sampleFeeds(),
  collections: [] as (Collection & { posts: number[] })[],
});

export let now = fresh();
/** A fresh start for every round of the loop. */
export const resetSamples = () => (now = fresh());
export const look: { theme: 'white' | 'black' } = { theme: 'white' };

let last = 900;
export const nextId = () => last++;

export const allPosts = () => [...now.posts, ...now.inside, ...now.replies];
export const change = (id: number, to: (post: FeedItemResponse) => void) => {
  for (const one of allPosts()) if (one.id === id) to(one);
};
/** What a question of the app has with it. */
interface Parts {
  /** The first and the second part of the address that can differ. */
  id: number;
  other: number;
  key: string;
  query: URLSearchParams;
  form?: FormData;
  body: Record<string, unknown>;
}
export type Answer = [verb: string, address: RegExp, answer: (parts: Parts) => unknown];
export const page = <T>(data: T[]) => ({ data, meta: {} });
