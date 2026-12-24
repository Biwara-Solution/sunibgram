import { useAuthStore } from '@/stores/authStore';
import { api } from './api';

/** Writes a crash of the page to the server log. Only for people who are logged in, and it never fails. */
export function reportCrash(error: Error & { digest?: string }): void {
  const { token } = useAuthStore.getState();
  if (!token) return;
  const message = `${error.name}: ${error.message}${error.digest ? ` (${error.digest})` : ''}`;
  void api
    .post('/api/feedback/crash', { message: message.slice(0, 300), stack: (error.stack ?? '').slice(0, 1000), page: location.pathname }, token)
    .catch(() => undefined);
}
