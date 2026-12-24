'use client';

import { keepPreviousData, useQuery, useQueryClient } from '@tanstack/react-query';
import { ApiError } from '@/lib/api';
import { getInsights, getPostInsights } from '@/lib/services/insights';
import { getThreadFeed } from '@/lib/services/threads';
import { findPost } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';

export function useInsights(days: number) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['insights', days],
    queryFn: () => getInsights(days, token!),
    enabled: !!token,
    placeholderData: keepPreviousData,
  });
}

/** One post of the reader with its numbers. */
export function usePostInsights(id: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const enabled = !!token && Number.isInteger(id) && id > 0;
  const post = useQuery({
    queryKey: ['threads', 'one', id],
    queryFn: () => getThreadFeed(id, token!),
    initialData: () => findPost(queryClient, id),
    enabled,
  });
  const numbers = useQuery({ queryKey: ['insights', 'post', id], queryFn: () => getPostInsights(id, token!), enabled });
  const status = numbers.error instanceof ApiError ? numbers.error.status : undefined;
  return {
    post: post.data,
    numbers: numbers.data,
    isGone: !(id > 0) || status === 404,
    isForbidden: status === 403,
    failed: post.isError || numbers.isError,
    retry: () => {
      void post.refetch();
      void numbers.refetch();
    },
  };
}
