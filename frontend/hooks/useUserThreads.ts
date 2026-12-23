'use client';

import { getMyThreads } from '@/lib/services/threads';
import { usePostList } from './usePostList';

export function useUserThreads(
  userId: number | string | null | undefined,
  options?: { enabled?: boolean }
) {
  return usePostList(
    ['threads', userId],
    (params, token) => getMyThreads(userId!, params, token),
    { enabled: !!userId && (options?.enabled ?? true) }
  );
}
