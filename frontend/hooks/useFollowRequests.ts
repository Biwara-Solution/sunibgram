'use client';

import { useQuery } from '@tanstack/react-query';
import { getRequestedIds } from '@/lib/services/follows';
import { useAuthStore } from '@/stores/authStore';

export const requestedKey = ['follow-requests', 'sent'];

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
