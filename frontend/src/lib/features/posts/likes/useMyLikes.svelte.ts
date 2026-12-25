import { getLikes } from './api.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';

export function useMyLikes(enabled: () => boolean = () => true) {
  return usePages(
    () => ['likes', 'me'],
    getLikes,
    () => ({ enabled: enabled() }),
  );
}
