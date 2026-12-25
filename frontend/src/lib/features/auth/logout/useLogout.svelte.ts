import { goto } from '$app/navigation';
import { useQueryClient } from '@tanstack/svelte-query';
import { logout } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { chat } from '#lib/features/messages/chat.svelte.ts';

export function useLogout() {
  const queryClient = useQueryClient();

  /** Pass true when the server has ended the session already. */
  return async (isEnded = false) => {
    // Leaving must work without internet too, so a failed request does not stop it.
    if (!isEnded) await logout().catch(() => {});
    auth.signOut();
    queryClient.clear();
    chat.clear();
    void goto('/login', { replace: true });
  };
}
