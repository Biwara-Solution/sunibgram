import assert from 'node:assert/strict';
import { test } from 'vitest';
import { addFitting } from '#lib/features/messages/send-message/messageField.ts';
import type { Attachment } from '#lib/features/posts/create-post/parts.ts';

const file = (id: string, mb: number, problem?: string) =>
  ({ id, file: { size: mb * 1024 * 1024 }, problem }) as Attachment;
const ids = (files: Attachment[]) => files.map((f) => f.id).join('');

test('files that together are too big for one message are left out', () => {
  assert.equal(ids(addFitting([], [file('a', 12), file('b', 12)])), 'ab');
  assert.equal(ids(addFitting([file('a', 12)], [file('b', 13), file('c', 5)])), 'ac');
  assert.equal(ids(addFitting([], [file('a', 30, 'Too big. The limit is 20 MB.')])), 'a', 'it shows its own problem');
});
