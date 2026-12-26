import { getFollowingThreads } from './api.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';

export function useFollowingThreads(enabled: () => boolean = () => true) {
  return usePages(
    () => ['threads', 'following'],
    getFollowingThreads,
    () => ({ enabled: enabled() }),
  );
}
