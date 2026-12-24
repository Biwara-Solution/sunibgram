import { getLikes } from '#lib/services/threads.ts';
import { usePostList } from './usePostList.svelte.ts';

export function useMyLikes(enabled: () => boolean = () => true) {
  return usePostList(
    () => ['likes', 'me'],
    getLikes,
    () => ({ enabled: enabled() }),
  );
}
