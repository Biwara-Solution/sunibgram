import assert from 'node:assert/strict';
import { test } from 'vitest';
import { ApiError } from '#lib/platform/api/api.ts';
import { retryDelay, shouldRetry } from '#lib/platform/api/retry.ts';

const busy = new ApiError('try again', 503, { code: 'try_again' }, 2);

test('only what can work later is asked again, and not for ever', () => {
  assert.equal(shouldRetry(0, busy), true);
  assert.equal(shouldRetry(0, new ApiError('no connection', 0)), true);
  assert.equal(shouldRetry(3, busy), false);
  assert.equal(shouldRetry(0, new ApiError('gone', 404)), false);
  assert.equal(shouldRetry(0, new ApiError('too many', 429)), false);
});

test('apps wait different times, longer each time, and at least as long as the server asks', () => {
  const waits = (failures: number, error: unknown) => Array.from({ length: 200 }, () => retryDelay(failures, error));
  assert.ok(new Set(waits(1, busy)).size > 100);
  assert.ok(waits(0, busy).every((ms) => ms >= 2000 && ms <= 3000));
  assert.ok(Math.max(...waits(3, new Error('lost'))) > 4000);
  assert.ok(waits(20, new Error('lost')).every((ms) => ms <= 15_000));
});
