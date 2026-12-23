import { refreshOnce, type RefreshResult } from '@/lib/auth/refreshClient';
import { useAuthStore } from '@/stores/authStore';

// Renews the access token and stores the result. Safe to call from many places at once.
export async function renewSession(): Promise<RefreshResult> {
  const result = await refreshOnce();
  const { setToken, setInitialized, logout } = useAuthStore.getState();
  if (result.status === 'ok') {
    setToken(result.accessToken, result.sid);
    setInitialized(true);
  } else if (result.status === 'revoked') {
    logout(); // AuthGuard then clears cached data and opens the login page
  }
  return result;
}
