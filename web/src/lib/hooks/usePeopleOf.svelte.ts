import { createInfiniteQuery } from '@tanstack/svelte-query';
import { getFollowers, getFollowing } from '#lib/services/follows.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

export type PeopleKind = 'followers' | 'following';

export function usePeopleOf(userId: () => number, kind: () => PeopleKind) {
  return createInfiniteQuery(() => ({
    queryKey: [kind(), userId()],
    queryFn: ({ pageParam }) =>
      (kind() === 'followers' ? getFollowers : getFollowing)(userId(), auth.token!, { page: pageParam, limit: 20 }),
    initialPageParam: 1,
    getNextPageParam: ({ meta }) => (meta.page * meta.limit < meta.total ? meta.page + 1 : undefined),
    enabled: !!auth.token && userId() > 0,
  }));
}
