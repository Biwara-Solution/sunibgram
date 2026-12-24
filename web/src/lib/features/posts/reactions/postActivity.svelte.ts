import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { getReactions, type ReactionPage } from './api.ts';

export function useReactions(
  postId: () => number,
  kind: () => '' | 'likes' | 'reposts',
  enabled: () => boolean = () => true,
) {
  return usePages<ReactionPage>(
    () => ['reactions', postId(), kind()],
    (params, token) => getReactions(postId(), kind(), params, token),
    () => ({
      enabled: enabled(),
      freshFor: 0,
    }),
  );
}
