import assert from 'node:assert/strict';
import { QueryClient } from '@tanstack/svelte-query';
import { test } from 'vitest';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { addToCount, patchPost, removePost, removePostsBy, takeOutOfCommunity } from '#lib/features/posts/threadCache.ts';

const post = (id: number, more: object = {}) =>
  ({ id, type: 'POST', content: `post ${id}`, author: { id: 1, username: 'a' }, stats: { likes: 1, comments: 0 }, ...more }) as unknown as ThreadItem;

function lists(...entries: [string[], ThreadItem[]][]) {
  const client = new QueryClient();
  for (const [key, data] of entries) client.setQueryData(key, { pages: [{ data }], pageParams: [''] });
  const read = (key: string[]) => client.getQueryData<{ pages: { data: ThreadItem[] }[] }>(key)!.pages[0].data;
  return { client, read };
}

test('a change reaches every list, also inside a repost, a parent and a quote', () => {
  const { client, read } = lists(
    [['feed'], [post(1), post(2)]],
    [['profile'], [post(9, { type: 'REPOST', original_thread_id: 1 }), post(3, { parent_context: post(1) }), post(4, { quote: { id: 1, post: post(1) } })]],
  );
  const untouched = read(['feed'])[1];
  addToCount(client, 1, 'likes', 1);
  assert.equal(read(['feed'])[0].stats.likes, 2);
  const [repost, reply, quote] = read(['profile']);
  assert.equal(repost.stats.likes, 2);
  assert.equal(reply.parent_context!.stats.likes, 2);
  assert.equal(quote.quote!.post!.stats.likes, 2);
  assert.equal(read(['feed'])[1], untouched, 'a post that did not change must not draw again');
});

test('a count never goes below zero', () => {
  const { client, read } = lists([['feed'], [post(1)]]);
  addToCount(client, 1, 'comments', -1);
  assert.equal(read(['feed'])[0].stats.comments, 0);
});

test('a removed post leaves with its reposts, and undo puts it back in its place', () => {
  const { client, read } = lists([['feed'], [post(5), post(1), post(9, { type: 'REPOST', original_thread_id: 1 }), post(4, { quote: { id: 1, post: post(1) } })]]);
  const undo = removePost(client, 1);
  assert.deepEqual(read(['feed']).map((p) => p.id), [5, 4]);
  assert.equal(read(['feed'])[1].quote!.post, undefined, 'the quote stays without the post');
  undo();
  assert.deepEqual(read(['feed']).map((p) => p.id), [5, 1, 9, 4]);
});

test('undo does not bring back a list that changed since', () => {
  const { client, read } = lists([['feed'], [post(1), post(2)]]);
  const undo = removePost(client, 1);
  patchPost(client, 2, (p) => ({ ...p, content: 'newer' }));
  undo();
  assert.equal(read(['feed'])[0].content, 'newer');
});

test('hiding a person keeps their own profile', () => {
  const { client, read } = lists([['feed'], [post(1), post(2, { author: { id: 7 } }), post(3, { reposted_by_id: 7 })]]);
  client.setQueryData(['threads', 7], [post(2, { author: { id: 7 } })]);
  removePostsBy(client, 7);
  assert.deepEqual(read(['feed']).map((p) => p.id), [1]);
  assert.equal(client.getQueryData<ThreadItem[]>(['threads', 7])!.length, 1);
});

test('a post taken out of a community stays everywhere else', () => {
  const { client, read } = lists([['community', '4'], [post(1)]], [['feed'], [post(1, { community: { id: 4, name: 'c' } })]]);
  client.setQueryData(['community', 4, 'posts'], [post(1), post(2)]);
  takeOutOfCommunity(client, 1, 4);
  assert.deepEqual(client.getQueryData<ThreadItem[]>(['community', 4, 'posts'])!.map((p) => p.id), [2]);
  assert.equal(read(['feed'])[0].community, undefined);
});
