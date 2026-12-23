'use client';

import { getThreads } from '@/lib/services/threads';
import { usePostList } from './usePostList';

export function useThreads() {
  return usePostList(['threads', 'feed'], getThreads);
}
