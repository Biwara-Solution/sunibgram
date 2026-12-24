'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
import { blockUser, unblockUser } from '@/lib/services/blocks';
import { muteUser, unmuteUser } from '@/lib/services/mutes';
import { hideThread, unhideThread, type ThreadItem } from '@/lib/services/threads';
import { patchPost, patchPostsBy, postIdOf } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';

/** Not interested, Mute and Block. Each one folds the post into a line with Undo. */
export type FoldKind = 'hide' | 'mute' | 'block';

export function useFoldPost(post: ThreadItem) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const id = postIdOf(post);
  const author = post.author.id;

  const fold = (kind: FoldKind, folded: FoldKind | undefined) =>
    kind === 'hide'
      ? patchPost(queryClient, id, (item) => ({ ...item, folded }))
      : patchPostsBy(queryClient, author, (item) => ({ ...item, folded }));

  return useMutation({
    mutationFn: async ({ kind, undo }: { kind: FoldKind; undo?: boolean }) => {
      if (kind === 'hide') await (undo ? unhideThread : hideThread)(id, token!);
      else if (kind === 'mute') await (undo ? unmuteUser : muteUser)(author, token!);
      else await (undo ? unblockUser : blockUser)(author, token!);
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
  });
}
