import { auth } from '#lib/platform/session/auth.svelte.ts';
import { api } from '#lib/platform/api/api.ts';

/** Writes a crash of the page to the server log. Only for people who are logged in, and it never fails. */
export function reportCrash(error: Error): void {
  const { token } = auth;
  if (!token) return;
  const message = `${error.name}: ${error.message}`;
  void api
    .post('/api/feedback/crash', { message: message.slice(0, 300), stack: (error.stack ?? '').slice(0, 1000), page: location.pathname }, token)
    .catch(() => undefined);
}
