import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { bookmarkThread, likeThread, repostThread, unbookmarkThread, unlikeThread, unrepostThread } from './api.ts';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { patchPost, postIdOf } from '#lib/features/posts/threadCache.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';

const ACTIONS = {
  like: {
    flag: 'is_liked',
    count: 'likes',
    on: likeThread,
    off: unlikeThread,
    failed: 'Like was not saved.',
  },
  save: {
    flag: 'is_bookmarked',
    count: 'bookmarks',
    on: bookmarkThread,
    off: unbookmarkThread,
    failed: 'Post was not saved.',
  },
  repost: {
    flag: 'is_reposted',
    count: 'reposts',
    on: repostThread,
    off: unrepostThread,
    failed: 'Repost was not sent.',
  },
} as const;

export type PostAction = keyof typeof ACTIONS;

/** Like, save and repost. The post changes at once in every list, and goes back if the server refuses. */
export function useThreadActions(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  const set = (action: PostAction, on: boolean) => {
    const { flag, count } = ACTIONS[action];
    patchPost(queryClient, id, (item) =>
      !!item[flag] === on
        ? item
        : { ...item, [flag]: on, stats: { ...item.stats, [count]: Math.max(0, item.stats[count] + (on ? 1 : -1)) } },
    );
  };
  const mutation = createMutation(() => ({
    // One request at a time per post, so quick taps end in the state the reader sees.
    scope: { id: `post-${id}` },
    mutationFn: ({ action, on }: { action: PostAction; on: boolean }) =>
      (on ? ACTIONS[action].on : ACTIONS[action].off)(id, auth.token!),
    onMutate: ({ action, on }) => set(action, on),
    onError: (error, { action, on }) => {
      set(action, !on);
      toastError(error, ACTIONS[action].failed, () => mutation.mutate({ action, on }));
    },
    onSuccess: (_data, { action }) => {
      const list = { like: ['likes', 'me'], save: ['bookmarks', 'me'], repost: ['threads', 'me', 'reposts'] }[action];
      queryClient.removeQueries({ queryKey: list, type: 'inactive' });
      if (action !== 'save') return;
      // A post that leaves Saved leaves its collections too.
      queryClient.removeQueries({ queryKey: ['collections', 'posts'], type: 'inactive' });
      void queryClient.invalidateQueries({ queryKey: ['collections', 'list'] });
    },
  }));
  return (action: PostAction) => mutation.mutate({ action, on: !post()[ACTIONS[action].flag] });
}
