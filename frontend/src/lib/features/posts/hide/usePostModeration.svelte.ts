import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { blockUser, unblockUser } from '#lib/features/people/block-and-mute/blocks.ts';
import { muteUser, unmuteUser } from '#lib/features/people/block-and-mute/mutes.ts';
import { hideThread, unhideThread } from './api.ts';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { patchPost, patchPostsBy, postIdOf } from '#lib/features/posts/threadCache.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';

/** Not interested, Mute and Block. Each one folds the post into a line with Undo. */
export type FoldKind = 'hide' | 'mute' | 'block';

export function useFoldPost(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  const author = $derived(post().author.id);
  const fold = (kind: FoldKind, folded: FoldKind | undefined) =>
    kind === 'hide'
      ? patchPost(queryClient, id, (item) => ({ ...item, folded }))
      : patchPostsBy(queryClient, author, (item) => ({ ...item, folded }));
  const mutation = createMutation(() => ({
    mutationFn: async ({ kind, undo }: { kind: FoldKind; undo?: boolean }) => {
      if (kind === 'hide') await (undo ? unhideThread : hideThread)(id, auth.token!);
      else if (kind === 'mute') await (undo ? unmuteUser : muteUser)(author, auth.token!);
      else await (undo ? unblockUser : blockUser)(author, auth.token!);
    },
    onMutate: ({ kind, undo }) => fold(kind, undo ? undefined : kind),
    onError: (error, { kind, undo }) => {
      fold(kind, undo ? kind : undefined);
      toastError(error, "Couldn't save that.", () => mutation.mutate({ kind, undo }));
    },
    onSuccess: (_data, { kind }) => {
      if (kind === 'hide') return;
      // The same as when it is done on their profile (useAccountAction).
      void queryClient.invalidateQueries({ queryKey: ['profile', author] });
      void queryClient.invalidateQueries({ queryKey: [kind === 'mute' ? 'muted-users' : 'blocked-users'] });
      if (kind === 'block') {
        void queryClient.invalidateQueries({ queryKey: ['profile', 'me'] });
        void queryClient.invalidateQueries({ queryKey: ['chat'] });
      }
    },
  }));
  return mutation;
}
