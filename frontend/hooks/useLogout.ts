'use client';

import { useRouter } from 'next/navigation';
import { useQueryClient } from '@tanstack/react-query';
import { logout as logoutRequest } from '@/lib/services/auth';
import { useAuthStore } from '@/stores/authStore';
import { useChatStore } from '@/stores/chatStore';

export function useLogout() {
  const router = useRouter();
  const queryClient = useQueryClient();

  /** Pass true when the server has ended the session already. */
  return async (isEnded = false) => {
    const { token, logout } = useAuthStore.getState();
    // Leaving must work without internet too, so a failed request does not stop it.
    if (token && !isEnded) await logoutRequest(token).catch(() => {});
    await fetch('/auth/clear-session', { method: 'POST', headers: { 'Content-Type': 'application/json' } }).catch(() => {});
    logout();
    queryClient.clear();
    useChatStore.setState({ outgoing: [], typingByRoom: {} });
    router.replace('/login');
  };
}
