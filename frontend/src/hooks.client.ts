import type { HandleClientError } from '@sveltejs/kit/hooks';
import { ApiError } from '#lib/platform/api/api.ts';
import { reportCrash } from '#lib/platform/errors/reportCrash.ts';

/** Crashes after the page is drawn, such as in a click. A refusal of the server is no crash. */
const report = (error: unknown) => {
  if (error instanceof Error && !(error instanceof ApiError)) reportCrash(error);
};
addEventListener('error', (event) => report(event.error));
addEventListener('unhandledrejection', (event) => report(event.reason));

/** The error page has its own words. The log of the server gets the real ones. */
export const handleError: HandleClientError = ({ kind, error }) => {
  if (kind === 'app') return error;
  if (error instanceof Error) reportCrash(error);
  return kind === 'framework' ? error : { message: '' };
};
