import { usePostList } from '#lib/hooks/usePostList.svelte.ts';
import { getReactions, type ReactionPage } from '#lib/services/threads.ts';

export function useReactions(
  postId: () => number,
  kind: () => '' | 'likes' | 'reposts',
  enabled: () => boolean = () => true,
) {
  return usePostList<ReactionPage>(
    () => ['reactions', postId(), kind()],
    (params, token) => getReactions(postId(), kind(), params, token),
    () => ({
      enabled: enabled(),
      freshFor: 0,
    }),
  );
}
