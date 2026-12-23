'use client';

import { getFollowingThreads } from '@/lib/services/threads';
import { usePostList } from './usePostList';

export function useFollowingThreads(enabled = true) {
  return usePostList(['threads', 'following'], getFollowingThreads, { enabled });
}
