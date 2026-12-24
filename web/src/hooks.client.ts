import type { HandleClientError } from '@sveltejs/kit/hooks';
import { reportCrash } from '#lib/platform/errors/reportCrash.ts';

/** The error page has its own words. The log of the server gets the real ones. */
export const handleError: HandleClientError = ({ kind, error }) => {
  if (kind === 'app') return error;
  if (error instanceof Error) reportCrash(error);
  return kind === 'framework' ? error : { message: '' };
};
