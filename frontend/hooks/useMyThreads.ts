'use client';

import { getMyThreads } from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';
import { usePostList } from './usePostList';

export function useMyThreads() {
  const userId = useAuthStore((s) => s.user?.id);
  return usePostList(['threads', 'me'], (params, token) => getMyThreads(userId!, params, token), {
    enabled: !!userId,
  });
}
