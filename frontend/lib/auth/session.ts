import { refreshOnce, type RefreshResult } from '@/lib/auth/refreshClient';
import type { AuthSessionResponse } from '@/lib/services/auth';
import { useAuthStore } from '@/stores/authStore';

// Renews the access token and stores the result. Safe to call from many places at once.
export async function renewSession(): Promise<RefreshResult> {
  const result = await refreshOnce();
  const { setToken, setInitialized, logout, user } = useAuthStore.getState();
  if (result.status === 'ok') {
    setToken(result.accessToken, result.sid);
    setInitialized(true);
  } else if (result.status === 'revoked') {
    logout(!!user); // AuthGuard then clears cached data and opens the login page
  }
  return result;
}

/** Keeps a new session in this browser, and signs in. */
export async function startSession({ access_token, sid }: AuthSessionResponse): Promise<void> {
  const saved = await fetch('/auth/set-session', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ sid }),
  });
  if (!saved.ok) throw new Error('session not saved');
  useAuthStore.getState().setToken(access_token, sid);
}
