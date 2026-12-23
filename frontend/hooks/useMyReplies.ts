'use client';

import { getMyReplies } from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';
import { usePostList } from './usePostList';

export function useMyReplies() {
  const userId = useAuthStore((s) => s.user?.id);
  return usePostList(['threads', 'me', 'replies'], (params, token) => getMyReplies(userId!, params, token), {
    enabled: !!userId,
  });
}
