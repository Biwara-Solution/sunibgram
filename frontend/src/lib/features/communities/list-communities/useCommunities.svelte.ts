import { createQuery } from '@tanstack/svelte-query';
import { findCommunities } from '#lib/features/explore/search/api.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';

export const joinedKey = ['communities', 'joined'];

/** The reader's own communities. The ones they keep on top come first, then the ones joined last. */
export function useJoinedCommunities() {
  return createQuery(() => ({
    queryKey: joinedKey,
    // shortcut: the first 100. Load more pages when someone is in more communities than that.
    queryFn: () => findCommunities({ membership: 'joined' }, { limit: 100 }, auth.token!),
    enabled: !!auth.token,
    select: ({ data }) => data,
  }));
}

export function useCommunitiesToJoin(category: () => string) {
  return usePages(
    () => ['communities', 'join', category()],
    (params, token) => findCommunities({ membership: 'not_joined', category: category() }, params, token),
  );
}

export function useFoundCommunities(q: () => string) {
  return usePages(
    () => ['communities', 'search', q()],
    (params, token) => findCommunities({ q: q() }, params, token),
  );
}
