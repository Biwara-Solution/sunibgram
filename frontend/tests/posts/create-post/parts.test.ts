import assert from 'node:assert/strict';
import { test } from 'vitest';
import { canSend, newChoice, newPart, pollProblem, type PollChoice } from '#lib/features/posts/create-post/parts.ts';

test('a poll waits for its photos', () => {
  const image = new File(['a'], 'a.jpg');
  const poll = (...more: Partial<PollChoice>[]) => ({
    hours: 24,
    choices: more.map((part, i) => ({ ...newChoice(`Choice ${i}`), ...part })),
  });
  const sendable = (...more: Partial<PollChoice>[]) => canSend({ ...newPart('Which one?'), poll: poll(...more) });
  assert.equal(sendable({}, {}), true);
  assert.equal(sendable({ preparing: true }, {}), false);
  assert.equal(sendable({ image }, { preparing: true }), false);
  assert.equal(pollProblem(poll({ image }, { preparing: true })), 'Preparing photos');
  assert.equal(sendable({ image }, {}), false);
  assert.equal(sendable({ image }, { image }), true);
});
