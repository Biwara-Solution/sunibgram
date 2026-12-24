import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import { errorText } from '#lib/errorText.ts';
import { blockUser, unblockUser } from '#lib/services/blocks.ts';
import { muteUser, unmuteUser } from '#lib/services/mutes.ts';
import { hideThread, unhideThread, type ThreadItem } from '#lib/services/threads.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { patchPost, patchPostsBy, postIdOf } from '#lib/threadCache.ts';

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
  return createMutation(() => ({
    mutationFn: async ({ kind, undo }: { kind: FoldKind; undo?: boolean }) => {
      if (kind === 'hide') await (undo ? unhideThread : hideThread)(id, auth.token!);
      else if (kind === 'mute') await (undo ? unmuteUser : muteUser)(author, auth.token!);
      else await (undo ? unblockUser : blockUser)(author, auth.token!);
    },
    onMutate: ({ kind, undo }) => fold(kind, undo ? undefined : kind),
    onError: (error, { kind, undo }) => {
      fold(kind, undo ? kind : undefined);
      toast.error(errorText(error, "Couldn't save that. Try again."));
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
}
