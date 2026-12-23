'use client';

import { getMyReplies } from '@/lib/services/threads';
import { usePostList } from './usePostList';

export function useUserReplies(
  userId: number | string | null | undefined,
  options?: { enabled?: boolean }
) {
  return usePostList(
    ['threads', userId, 'replies'],
    (params, token) => getMyReplies(userId!, params, token),
    { enabled: !!userId && (options?.enabled ?? true) }
  );
}
