import { getFollowingThreads } from '#lib/services/threads.ts';
import { usePostList } from './usePostList.svelte.ts';

export function useFollowingThreads(enabled: () => boolean = () => true) {
  return usePostList(
    () => ['threads', 'following'],
    getFollowingThreads,
    () => ({ enabled: enabled() }),
  );
}
