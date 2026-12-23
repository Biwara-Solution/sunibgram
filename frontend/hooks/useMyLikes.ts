'use client';

import { getLikes } from '@/lib/services/threads';
import { usePostList } from './usePostList';

export function useMyLikes(enabled = true) {
  return usePostList(['likes', 'me'], getLikes, { enabled });
}
