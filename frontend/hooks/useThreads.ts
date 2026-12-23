'use client';

import { getThreads } from '@/lib/services/threads';
import { usePostList } from './usePostList';

export function useThreads() {
  return usePostList(['threads', 'feed'], getThreads, { freshFor: 30 * 60_000 });
}
