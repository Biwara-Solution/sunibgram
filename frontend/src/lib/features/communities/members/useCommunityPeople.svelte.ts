import type { CommunityRole } from '#lib/features/communities/community.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { getCommunityPeople } from './api.ts';

export function useCommunityPeople(
  id: () => number,
  role: () => CommunityRole | undefined = () => undefined,
  q: () => string = () => '',
) {
  return usePages(
    () => ['community', id(), 'people', role() ?? '', q()],
    (params, token) => getCommunityPeople(id(), { role: role(), q: q() }, params, token),
    () => ({
      enabled: id() > 0,
    }),
  );
}
