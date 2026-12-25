import { ApiError } from './api.ts';

const LONGEST = 15_000;

/** Asking again does not change a "not found" or a "not allowed". */
export const shouldRetry = (failures: number, error: unknown) =>
  failures < 3 && !(error instanceof ApiError && error.status >= 400 && error.status < 500);

/**
 * A random time that can be longer after each failure. When every app waited the same time, a server that
 * just came back would get all of them at the same moment.
 */
export const retryDelay = (failures: number, error: unknown) =>
  (error instanceof ApiError ? error.retryAfter * 1000 : 0) + Math.random() * Math.min(LONGEST, 1000 * 2 ** failures);
