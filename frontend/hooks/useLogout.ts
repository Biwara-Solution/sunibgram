'use client';

import { useRouter } from 'next/navigation';
import { useQueryClient } from '@tanstack/react-query';
import { logout as logoutRequest } from '@/lib/services/auth';
import { useAuthStore } from '@/stores/authStore';
import { useChatStore } from '@/stores/chatStore';

export function useLogout() {
  const router = useRouter();
  const queryClient = useQueryClient();

  return async () => {
    const { token, logout } = useAuthStore.getState();
    // Leaving must work without internet too, so a failed request does not stop it.
    if (token) await logoutRequest(token).catch(() => {});
    await fetch('/auth/clear-session', { method: 'POST' }).catch(() => {});
    logout();
    queryClient.clear();
    useChatStore.setState({ outgoing: [], typingByRoom: {} });
    router.replace('/login');
  };
}
