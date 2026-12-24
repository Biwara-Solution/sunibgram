import { ApiError } from '#lib/api.ts';
import { errorText } from '#lib/errorText.ts';

/** Why a code or password was refused, in a few words. */
export const codeErrorText = (error: unknown, fallback: string) =>
  error instanceof ApiError && error.status === 429 ? 'Too many tries. Wait 10 minutes.' : errorText(error, fallback);
