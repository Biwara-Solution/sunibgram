import assert from 'node:assert/strict';
import { test } from 'vitest';
import { decodeMentionsForEditing, encodeMentions } from '#lib/features/people/mention/mentions.ts';

test('a mention survives editing, and a typed name nobody picked stays text', () => {
  const stored = 'hi @[eko.hi|9] and @[dina|4], not @someone';
  const { text, mentionMap } = decodeMentionsForEditing(stored);
  assert.equal(text, 'hi @eko.hi and @dina, not @someone');
  assert.equal(encodeMentions(text, mentionMap), stored);
});
