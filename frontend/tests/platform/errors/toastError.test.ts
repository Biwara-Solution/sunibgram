import { toast } from 'svelte-sonner';
import { expect, test, vi } from 'vitest';
import { ApiError } from '#lib/platform/api/api.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';

vi.mock('svelte-sonner', () => ({ toast: { error: vi.fn() } }));

test('a failed action says what failed, and offers a retry only when it can help', () => {
  const retry = vi.fn();
  const shown = (error: unknown, again?: () => void) => {
    toastError(error, "Couldn't follow.", again);
    const [words, options] = vi.mocked(toast.error).mock.lastCall!;
    return [words, !!options?.action];
  };
  vi.stubGlobal('navigator', { onLine: true });
  expect(shown(new ApiError('', 0, { code: '' }), retry)).toEqual(["Couldn't follow. No connection.", true]);
  expect(shown(new ApiError('', 500, { code: 'server_error' }), retry)).toEqual(["Couldn't follow.", true]);
  expect(shown(new ApiError('', 500, { code: 'server_error' }))).toEqual(["Couldn't follow. Try again.", false]);
  expect(shown(new ApiError('', 403, { code: 'blocked' }), retry)).toEqual(['You cannot do this with this account.', false]);
  expect(shown(new ApiError('', 400, { code: 'unknown' }), retry)).toEqual(["Couldn't follow.", false]);
});
