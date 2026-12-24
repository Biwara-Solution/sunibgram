import { getThreads } from '#lib/services/threads.ts';
import { usePostList } from './usePostList.svelte.ts';

export function useThreads() {
  return usePostList(
    () => ['threads', 'feed'],
    getThreads,
    () => ({ freshFor: 30 * 60_000 }),
  );
}
