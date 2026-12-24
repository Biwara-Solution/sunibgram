import { refreshOnce, type RefreshResult } from './refreshClient.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

/** Renews the access token and keeps the result. Safe to call from many places at once. */
export async function renewSession(): Promise<RefreshResult> {
  const result = await refreshOnce();
  if (result.status === 'ok') auth.signIn(result.accessToken);
  else if (result.status === 'revoked') auth.signOut(!!auth.user); // AuthGuard then clears cached data and opens the login page
  return result;
}
