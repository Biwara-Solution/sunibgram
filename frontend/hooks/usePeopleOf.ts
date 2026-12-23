'use client';

import { useInfiniteQuery } from '@tanstack/react-query';
import { getFollowers, getFollowing } from '@/lib/services/follows';
import { useAuthStore } from '@/stores/authStore';

export type PeopleKind = 'followers' | 'following';

export function usePeopleOf(userId: number, kind: PeopleKind) {
  const token = useAuthStore((s) => s.token);
  return useInfiniteQuery({
    queryKey: [kind, userId],
    queryFn: ({ pageParam }) =>
      (kind === 'followers' ? getFollowers : getFollowing)(userId, token!, { page: pageParam, limit: 20 }),
    initialPageParam: 1,
    getNextPageParam: ({ meta }) => (meta.page * meta.limit < meta.total ? meta.page + 1 : undefined),
    enabled: !!token && userId > 0,
  });
}
