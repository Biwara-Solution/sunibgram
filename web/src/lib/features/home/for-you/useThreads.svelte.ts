import { getThreads } from './api.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';

export function useThreads() {
  return usePages(
    () => ['threads', 'feed'],
    getThreads,
    () => ({ freshFor: 30 * 60_000 }),
  );
}
