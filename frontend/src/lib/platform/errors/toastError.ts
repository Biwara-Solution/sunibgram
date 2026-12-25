import { toast } from 'svelte-sonner';
import { ApiError } from '#lib/platform/api/api.ts';
import { errorText } from './errorText.ts';

/**
 * A failed action, at the bottom of the screen. `retry` repeats it, so give it only for an action that may run twice.
 * The button stays away when the server refused, because the same answer would come back.
 * `text` says only what did not happen: "Couldn't follow."
 */
export function toastError(error: unknown, text: string, retry?: () => void) {
  const refused = error instanceof ApiError && error.status >= 400 && error.status < 500;
  const reason = errorText(error, '');
  // "No connection." alone does not say what was lost. What the server refused has its own words.
  const words = refused ? reason || text : `${text} ${reason || (retry ? '' : 'Try again.')}`.trim();
  toast.error(words, {
    duration: 6000,
    action: retry && !refused ? { label: 'Try again', onClick: retry } : undefined,
  });
}
