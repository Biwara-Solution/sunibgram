import { goto } from '$app/navigation';
import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { postIdOf, removePost } from '#lib/features/posts/threadCache.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { archiveThread } from './api.ts';

/** Takes the reader's own post out of every list, for everyone, until they restore it. */
export function useArchivePost(post: () => ThreadItem, onArchived?: () => void) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  return createMutation(() => ({
    mutationFn: () => archiveThread(id, true, auth.token!),
    onSuccess: () => {
      onArchived?.();
      const putBack = removePost(queryClient, id);
      const reload = () => void queryClient.invalidateQueries({ queryKey: ['archive'] });
      reload();
      // The card is gone by then, so this does not use its hooks.
      const undo = () =>
        archiveThread(id, false, auth.token!).then(
          () => {
            putBack();
            reload();
          },
          (error: unknown) => toastError(error, "Couldn't restore it.", undo),
        );
      toast('Post archived', { action: { label: 'Undo', onClick: undo } });
    },
    onError: (error) => toastError(error, "Couldn't archive the post."),
  }));
}

export function useRestorePost(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => archiveThread(post().id, false, auth.token!),
    onSuccess: () => {
      const { id } = post();
      toast('Post restored', { action: { label: 'View', onClick: () => goto(`/thread/${id}`) } });
      removePost(queryClient, id);
      // It is back at its old place, which can be on any page of these lists.
      for (const queryKey of [
        ['threads', 'me'],
        ['user-media'],
        ['community'],
        ['bookmarks'],
        ['collections'],
        ['feeds'],
        ['likes'],
      ]) {
        void queryClient.invalidateQueries({ queryKey });
      }
    },
  }));
}
