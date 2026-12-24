import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { getCommunityEvents } from './api.ts';

export function useCommunityEvents(communityId: () => number) {
  return usePages(
    () => ['community-events', communityId()],
    (params, token) => getCommunityEvents(communityId(), params, token),
  );
}
