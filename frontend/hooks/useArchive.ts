'use client';

import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { countOldPosts, getArchive, setArchiveAfter } from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';
import { usePostList } from './usePostList';

export function useArchive(q: string) {
  return usePostList(['archive', q], (params, token) => getArchive(q, params, token));
}

export function useCountOldPosts(days: number) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['archive-old', days],
    queryFn: () => countOldPosts(days, token!),
    enabled: !!token && days > 0,
    gcTime: 0,
  });
}

export function useArchiveAfter() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (days: number) => setArchiveAfter(days, token!),
    onSuccess: (_, days) => {
      void queryClient.invalidateQueries({ queryKey: ['user-settings', 'me'] });
      if (days === 0) return;
      void queryClient.invalidateQueries({ queryKey: ['archive'] });
      void queryClient.invalidateQueries({ queryKey: ['threads', 'me'] });
    },
  });
}
