import type { InfiniteData, QueryClient, QueryFilters, QueryKey } from '@tanstack/svelte-query';
import type { FeedStats, ThreadItem, ThreadListResponse } from '#lib/services/threads.ts';

// A post can be in many cached lists at once: feeds, profiles, search, communities, a post page.
// These helpers change it in every one of them, so nothing has to be downloaded again.

const REMOVED = Symbol('removed');
type Change = (post: ThreadItem) => ThreadItem | null;

/** A repost shows another post. Likes, saves and replies belong to that one. */
export function postIdOf(post: ThreadItem): number {
  return post.type === 'REPOST' && post.original_thread_id ? post.original_thread_id : post.id;
}

function isPost(value: object): value is ThreadItem {
  return 'id' in value && 'stats' in value && 'author' in value && 'content' in value;
}

/** Returns the same object when nothing in it changed, so only changed posts draw again. */
function walk(value: unknown, change: Change): unknown {
  if (typeof value !== 'object' || value === null) return value;
  if (Array.isArray(value)) {
    const next = value.map((item) => walk(item, change)).filter((item) => item !== REMOVED);
    return next.length === value.length && next.every((item, i) => item === value[i]) ? value : next;
  }
  if (isPost(value)) {
    const next = change(value);
    if (!next) return REMOVED;
    const parent = next.parent_context && walk(next.parent_context, change);
    const quoted = next.quote?.post && walk(next.quote.post, change);
    if (parent === next.parent_context && quoted === next.quote?.post) return next;
    return {
      ...next,
      parent_context: parent === REMOVED ? undefined : parent,
      // A quote stays without the post it shows.
      ...(next.quote && { quote: { ...next.quote, post: quoted === REMOVED ? undefined : quoted } }),
    };
  }
  let next: Record<string, unknown> | undefined;
  for (const [key, item] of Object.entries(value)) {
    const changed = walk(item, change);
    if (changed === item) continue;
    next ??= { ...value };
    next[key] = changed === REMOVED ? undefined : changed;
  }
  return next ?? value;
}

/** The answer puts every changed list back, except a list that changed again since. */
function changePosts(queryClient: QueryClient, change: Change, filters?: QueryFilters): () => void {
  const undo: (() => void)[] = [];
  for (const query of queryClient.getQueryCache().findAll(filters)) {
    const next = walk(query.state.data, change);
    if (next === query.state.data || next === REMOVED) continue;
    const { data: before, dataUpdatedAt: updatedAt } = query.state;
    // Keep the old time: the rest of the list did not get newer.
    const after = queryClient.setQueryData(query.queryKey, next, { updatedAt });
    undo.push(() => {
      if (query.state.data === after) queryClient.setQueryData(query.queryKey, before, { updatedAt });
      else void queryClient.invalidateQueries({ queryKey: query.queryKey, exact: true });
    });
  }
  return () => undo.forEach((putBack) => putBack());
}

export function patchPost(queryClient: QueryClient, id: number, change: (post: ThreadItem) => ThreadItem) {
  changePosts(queryClient, (post) => (postIdOf(post) === id ? change(post) : post));
}

export function patchPostsBy(queryClient: QueryClient, userId: number, change: (post: ThreadItem) => ThreadItem) {
  changePosts(queryClient, (post) => (post.author.id === userId ? change(post) : post));
}

export function addToCount(queryClient: QueryClient, id: number, count: keyof FeedStats, by: number) {
  patchPost(queryClient, id, (post) => ({
    ...post,
    stats: { ...post.stats, [count]: Math.max(0, post.stats[count] + by) },
  }));
}

/** Takes a post and its reposts out of every list. The answer puts them back. */
export function removePost(queryClient: QueryClient, id: number): () => void {
  return changePosts(queryClient, (post) => (postIdOf(post) === id ? null : post));
}

/** Out of the lists of the community. Everywhere else the post stays, without the community. */
export function takeOutOfCommunity(queryClient: QueryClient, id: number, communityId: number) {
  changePosts(queryClient, (post) => (postIdOf(post) === id ? null : post), { queryKey: ['community', communityId] });
  patchPost(queryClient, id, (post) => ({ ...post, community: undefined, pinned_by_admin: false }));
}

/** Out of every list except the ones on their own profile. */
export function removePostsBy(queryClient: QueryClient, userId: number) {
  changePosts(
    queryClient,
    (post) => (post.author.id === userId || post.reposted_by_id === userId ? null : post),
    { predicate: ({ queryKey }) => queryKey[0] !== 'threads' || queryKey[1] !== userId },
  );
}

/** A post that some list has already loaded, so its page can show it at once. */
export function findPost(queryClient: QueryClient, id: number): ThreadItem | undefined {
  let found: ThreadItem | undefined;
  changePosts(queryClient, (post) => {
    if (post.id === id) found ??= post;
    return post;
  });
  return found;
}

/** Puts a post on top of a list, under the pinned one, or right after another post. */
function insertPost(queryClient: QueryClient, queryKey: QueryKey, post: ThreadItem, after?: number) {
  for (const { queryKey: key, state } of queryClient.getQueryCache().findAll({ queryKey, exact: after === undefined })) {
    const list = state.data as InfiniteData<ThreadListResponse> | undefined;
    const first = list?.pages?.[0];
    if (!first) continue;
    const top = first.data[0];
    const pinned = (key[1] === 'me' && top?.is_pin) || top?.pinned_by_admin || top?.pinned_by_event_admin ? 1 : 0;
    const at = after === undefined ? pinned : first.data.findIndex((item) => item.id === after) + 1;
    if (after !== undefined && at === 0) continue;
    const pages = [{ ...first, data: first.data.toSpliced(at, 0, post) }, ...list.pages.slice(1)];
    queryClient.setQueryData(key, { ...list, pages }, { updatedAt: state.dataUpdatedAt });
  }
}

/** Shows the reader's new post in every loaded list that would have it, without loading one again. */
export function addPost(queryClient: QueryClient, post: ThreadItem, parent?: ThreadItem) {
  if (post.parent_id) {
    addToCount(queryClient, post.parent_id, 'comments', 1);
    insertPost(queryClient, ['thread-replies'], post, post.parent_id);
    insertPost(queryClient, ['threads', 'me', 'replies'], { ...post, parent_context: parent });
    return;
  }
  insertPost(queryClient, ['threads', 'me'], post);
  insertPost(queryClient, ['threads', 'feed'], post);
  if (post.community) {
    insertPost(queryClient, ['community', post.community.id, 'threads', 'latest'], post);
    insertPost(queryClient, ['community', post.community.id, 'threads', 'top'], post);
  }
  if (post.event_id) insertPost(queryClient, ['event', post.event_id, 'threads'], post);
}
