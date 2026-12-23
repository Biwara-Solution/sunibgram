'use client';

import { getBookmarks } from '@/lib/services/threads';
import { usePostList } from './usePostList';

export function useMyBookmarks(enabled = true) {
  return usePostList(['bookmarks', 'me'], getBookmarks, { enabled });
}
