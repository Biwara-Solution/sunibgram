import assert from 'node:assert/strict';
import { test } from 'vitest';
import { shortTimeAgo } from '#lib/platform/time/time.ts';

test('times are short', () => {
  assert.equal(shortTimeAgo('just now'), 'now');
  assert.equal(shortTimeAgo('5 days ago'), '5d');
  assert.equal(shortTimeAgo('2 months ago'), '2mo');
});
