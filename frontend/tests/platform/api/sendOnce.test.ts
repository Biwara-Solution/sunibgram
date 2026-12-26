import assert from 'node:assert/strict';
import { test } from 'vitest';
import { sendOnce } from '#lib/platform/api/sendOnce.ts';

test('the same content keeps its key until it has arrived', async () => {
  const once = sendOnce();
  const keys: (string | undefined)[] = [];
  const fails = (key?: string) => {
    keys.push(key);
    return Promise.reject(new Error('no answer'));
  };
  const arrives = (key?: string) => {
    keys.push(key);
    return Promise.resolve('made');
  };
  const photo = new File(['a'], 'a.jpg', { lastModified: 1 });
  await assert.rejects(once({ text: 'hi', photo }, fails));
  assert.equal(await once({ text: 'hi', photo }, arrives), 'made');
  assert.ok(keys[0]);
  assert.equal(keys[1], keys[0], 'sent again');

  await once({ text: 'hi', photo }, arrives);
  assert.notEqual(keys[2], keys[1], 'the same words on purpose, a second time');
});

test('other content, also only another file, gets another key', async () => {
  const once = sendOnce();
  const keys: (string | undefined)[] = [];
  const fails = (key?: string) => {
    keys.push(key);
    return Promise.reject(new Error('no answer'));
  };
  await assert.rejects(once([new File(['a'], 'a.jpg', { lastModified: 1 })], fails));
  await assert.rejects(once([new File(['a'], 'b.jpg', { lastModified: 1 })], fails));
  assert.notEqual(keys[0], keys[1]);
});
