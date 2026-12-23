'use client';

import { useInfiniteQuery, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { answerFollowRequest, getFollowRequests, getRequestedIds } from '@/lib/services/follows';
import { useAuthStore } from '@/stores/authStore';

export const requestedKey = ['follow-requests', 'sent'];
export const receivedKey = ['follow-requests', 'received'];

/** True while a private account still has to answer. One small list serves every Follow button. */
export function useIsRequested(userId: number): boolean {
  const token = useAuthStore((s) => s.token);
  const { data } = useQuery({
    queryKey: requestedKey,
    queryFn: () => getRequestedIds(token!),
    enabled: !!token,
    staleTime: Infinity,
    select: (ids) => ids.includes(userId),
  });
  return !!data;
}

/** The people who asked to follow the reader. */
export function useFollowRequests() {
  const token = useAuthStore((s) => s.token);
  return useInfiniteQuery({
    queryKey: receivedKey,
    queryFn: ({ pageParam }) => getFollowRequests(token!, { page: pageParam, limit: 20 }),
    initialPageParam: 1,
    getNextPageParam: ({ meta }) => (meta.page * meta.limit < meta.total ? meta.page + 1 : undefined),
    enabled: !!token,
    staleTime: 60_000,
  });
}

export function useAnswerRequest() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ userId, accept }: { userId: number; accept: boolean }) =>
      answerFollowRequest(userId, accept, token!),
    onSuccess: (_data, { accept, userId }) => {
      void queryClient.invalidateQueries({ queryKey: receivedKey });
      if (!accept) return;
      void queryClient.invalidateQueries({ queryKey: ['profile', 'me'] });
      void queryClient.invalidateQueries({ queryKey: ['profile', userId] });
    },
    onError: () => toast.error("Couldn't save your answer. Try again."),
  });
}
