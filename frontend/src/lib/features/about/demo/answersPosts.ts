import type { FollowUser } from '#lib/features/people/person.ts';
import type { MentionUser } from '#lib/features/people/mention/api.ts';
import type { BackendProfileResponse } from '#lib/features/people/profile.ts';
import type { FeedItemResponse, PollResponse } from '#lib/features/posts/post.ts';
import { cleanTopic } from '#lib/features/feeds/feedText.ts';
import type { OpenFeed } from '#lib/features/feeds/feed.ts';
import { DIMAS, inHours, ME, PEOPLE, SARI, YOGA } from './samplePeople.ts';
import { post, sampleInsights } from './samplePosts.ts';
import { allPosts, change, look, nextId, now, page, type Answer } from './sampleState.ts';

const newestFirst = (posts: FeedItemResponse[]) =>
  page(posts.sort((a, b) => Date.parse(b.created_at) - Date.parse(a.created_at)));

const profile = (id: number): BackendProfileResponse => {
  const p = PEOPLE.find((one) => one.id === id) ?? ME;
  return {
    user_id: p.id,
    username: p.username,
    name: p.name,
    bio: '',
    follower_count: 40 + p.id * 7,
    following_count: 30 + p.id * 3,
    faculty: p.faculty,
    is_following: p.id !== ME.id,
    onboarding_completed: true,
  };
};

const newPoll = (labels: string[]): PollResponse => ({
  poll_id: nextId(),
  ends_at: inHours(24),
  total_votes: 0,
  expired: false,
  user_voted_option_id: null,
  options: labels.map((label, i) => ({ option_id: 50 + i, label, vote_count: 0, percent: 0 })),
});

/** A post by the reader: to everyone, as a reply, in a community or about an event. */
export function makePost(form: FormData, community?: number): FeedItemResponse {
  const parent = Number(form.get('parent_id'));
  const quoted = now.posts.find((one) => one.id === Number(form.get('quote_id')));
  const labels = form.getAll('poll_options').map(String);
  const club = now.communities.find((one) => one.community_id === community);
  const event = now.events.find((one) => one.id === form.get('event_id'));
  const made = post(nextId(), ME, 0, String(form.get('content')), {
    ...(parent && { parent_id: parent, root_id: parent }),
    ...(quoted && { quote: { id: quoted.id, post: quoted } }),
    ...(labels.length > 0 && { poll: newPoll(labels) }),
    ...(form.has('day') && { ends_at: inHours(24) }),
    ...(club && { community: { id: club.community_id, name: club.community_name } }),
    ...(event && { event_id: event.id, event_name: event.title }),
  });
  if (parent) {
    now.replies.unshift(made);
    change(parent, (one) => one.stats.comments++);
  } else (club || event ? now.inside : now.posts).unshift(made);
  return made;
}

/** Posts with one of the topics, and posts by the people in the feed. */
const inFeed = ({ topics, people = [] }: OpenFeed) =>
  [...now.posts, ...now.inside].filter(
    ({ content, author }) =>
      people.some((p) => p.user_id === author.id) || topics.some((topic) => content.toLowerCase().includes(topic)),
  );

function makeFeed(body: Record<string, unknown>) {
  const ids = body.people as number[];
  const people = PEOPLE.filter((p) => ids.includes(p.id)).map((p) => ({ user_id: p.id, username: p.username }));
  const feed: OpenFeed = {
    id: nextId(),
    owner_id: ME.id,
    owner_name: ME.username,
    name: String(body.name),
    topics: (body.topics as string[]).map(cleanTopic),
    is_public: !!body.is_public,
    added: false,
    people_count: people.length,
    people,
  };
  now.feeds.push(feed);
  return { id: feed.id };
}

export const POST_ANSWERS: Answer[] = [
  ['GET', /^profile\/me$/, () => profile(ME.id)],
  ['GET', /^profile\/(\d+)$/, ({ id }) => profile(id)],
  [
    'GET',
    /^user-settings\/me$/,
    () => ({ user_id: ME.id, is_private: false, user_theme: look.theme, like_notices: true, archive_after_days: 0 }),
  ],
  [
    'GET',
    /^follows\/\d+\/following$/,
    () =>
      page<FollowUser>(
        PEOPLE.filter((p) => p !== ME).map((p) => ({
          user_id: p.id,
          username: p.username,
          name: p.name,
          faculty_name: p.faculty!.faculty_name,
          is_following: true,
          follows_you: true,
        })),
      ),
  ],
  ['GET', /^threads\/feed\/new-count$/, () => ({ count: 0 })],
  [
    'GET',
    /^threads\/mention$/,
    ({ query }) =>
      page<MentionUser>(
        PEOPLE.filter((p) => p !== ME && p.username.startsWith(query.get('q') ?? '')).map((p) => ({
          user_id: String(p.id),
          username: p.username,
          name: p.name,
          user_profile: '',
          is_following: true,
        })),
      ),
  ],
  ['GET', /^threads$/, () => ({ data: now.posts, meta: { last_id: 107 } })],
  ['GET', /^threads\/user\/(\d+)$/, ({ id }) => newestFirst(allPosts().filter((one) => one.author.id === id && !one.parent_id))],
  ['GET', /^threads\/following$/, () => page(now.posts.filter((one) => one.is_following && one.id !== 102))],
  [
    'GET',
    /^threads\/faculty$/,
    () =>
      newestFirst(
        [...now.inside, ...now.posts].filter(
          (one) => one.author.faculty?.faculty_id === ME.faculty!.faculty_id && !one.community,
        ),
      ),
  ],
  [
    'GET',
    /^threads\/(\d+)\/chain$/,
    ({ id }) => page([...allPosts().filter((one) => one.id === id), ...now.replies.filter((one) => one.parent_id === id)]),
  ],
  ['POST', /^threads\/(\d+)\/like$/, ({ id }) => change(id, (one) => ((one.is_liked = true), one.stats.likes++))],
  ['POST', /^threads\/(\d+)\/bookmark$/, ({ id }) => change(id, (one) => (one.is_bookmarked = true))],
  [
    'POST',
    /^threads\/(\d+)\/poll\/vote$/,
    ({ id }) =>
      change(id, (one) => {
        const poll = one.poll!;
        const chosen = poll.options[1];
        chosen.vote_count++;
        poll.total_votes++;
        poll.user_voted_option_id = chosen.option_id;
        poll.options.forEach((option) => (option.percent = (100 * option.vote_count) / poll.total_votes));
      }),
  ],
  ['POST', /^threads$/, ({ form }) => makePost(form!)],
  ['GET', /^bookmarks$/, () => page(allPosts().filter((one) => one.is_bookmarked))],
  [
    'GET',
    /^bookmark-collections$/,
    ({ query }) => ({
      data: now.collections.map(({ posts, ...one }) => ({
        ...one,
        item_count: posts.length,
        has_post: posts.includes(Number(query.get('post_id'))),
      })),
      saved_count: allPosts().filter((one) => one.is_bookmarked).length,
    }),
  ],
  [
    'POST',
    /^bookmark-collections$/,
    ({ body }) => {
      const id = nextId();
      now.collections.push({ id, name: String(body.name), item_count: 0, has_post: false, posts: [] });
      return { collection_id: id };
    },
  ],
  [
    'POST',
    /^bookmark-collections\/(\d+)\/threads$/,
    ({ id, body }) => void now.collections.find((one) => one.id === id)?.posts.push(Number(body.thread_id)),
  ],
  [
    'GET',
    /^bookmark-collections\/(\d+)\/threads$/,
    ({ id }) => page(allPosts().filter((one) => now.collections.find((c) => c.id === id)?.posts.includes(one.id))),
  ],
  ['GET', /^insights$/, ({ query }) => sampleInsights(Number(query.get('days')))],
  [
    'GET',
    /^feeds$/,
    () => ({ data: now.feeds, order: ['following', 'faculty', ...now.feeds.map((feed) => String(feed.id))] }),
  ],
  ['POST', /^feeds$/, ({ body }) => makeFeed(body)],
  ['GET', /^feeds\/(\d+)$/, ({ id }) => now.feeds.find((feed) => feed.id === id)],
  ['GET', /^feeds\/(\d+)\/threads$/, ({ id }) => page(inFeed(now.feeds.find((feed) => feed.id === id)!))],
  [
    'GET',
    /^users\/suggested/,
    () => ({
      data: [SARI, YOGA, DIMAS].map((p, i) => ({
        userId: p.id,
        user_profile_pic: '',
        username: p.username,
        name: p.name,
        is_following: false,
        faculty: p.faculty!.faculty_name,
        mutual_count: 3 - i,
      })),
    }),
  ],
  ['GET', /^follows\/me\/requested$/, () => ({ user_ids: [] })],
  ['GET', /^hashtags\/topics$/, () => page([])],
];
