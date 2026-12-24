import assert from 'node:assert/strict';
import { test } from 'vitest';
import { shortCount } from '#lib/ui/text/numbers.ts';

test('large numbers are never rounded up', () => {
  const want = { 0: '0', 999: '999', 1000: '1K', 3399: '3.3K', 100_500: '100K', 999_949: '999K', 1_000_000: '1M' };
  for (const [n, text] of Object.entries(want)) assert.equal(shortCount(Number(n)), text);
});
