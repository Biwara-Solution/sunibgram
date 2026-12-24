import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import { errorText } from '#lib/errorText.ts';
import {
  archiveThread,
  deleteThread,
  getThreadFeed,
  pinThread,
  updateReplyPermission,
  updateThread,
  type ThreadItem,
  type ThreadMutationParams,
} from '#lib/services/threads.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { addToCount, patchPost, patchPostsBy, postIdOf, removePost } from '#lib/threadCache.ts';

export function useEditPost(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  return createMutation(() => ({
    mutationFn: async (params: ThreadMutationParams) => {
      await updateThread(id, params, auth.token!);
      return getThreadFeed(id, auth.token!);
    },
    onSuccess: (saved) =>
      patchPost(queryClient, id, (item) => ({
        ...item,
        content: saved.content,
        media: saved.media,
        poll: saved.poll,
        updated_at: saved.updated_at,
      })),
  }));
}

export function useDeletePost(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  return createMutation(() => ({
    mutationFn: () => deleteThread(id, auth.token!),
    onSuccess: () => {
      const { parent_id } = post();
      if (parent_id) addToCount(queryClient, parent_id, 'comments', -1);
      removePost(queryClient, id);
    },
  }));
}

/** Takes the reader's own post out of every list, for everyone, until they restore it. */
export function useArchivePost(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  return createMutation(() => ({
    mutationFn: () => archiveThread(id, true, auth.token!),
    onSuccess: () => {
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
          () => toast.error("Couldn't restore", { action: { label: 'Try again', onClick: undo } }),
        );
      toast('Post archived', { action: { label: 'Undo', onClick: undo } });
    },
    onError: (error) => toast.error(errorText(error, "Couldn't archive the post")),
  }));
}

export function useRestorePost(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => archiveThread(post().id, false, auth.token!),
    onSuccess: () => {
      removePost(queryClient, post().id);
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

/** Puts the reader's own post on top of their profile, in place of the one that was there. */
export function usePinPost(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  const on = $derived(!post().is_pin);
  return createMutation(() => ({
    mutationFn: () => pinThread(id, on, auth.token!),
    onSuccess: () => {
      patchPostsBy(queryClient, post().author.id, (item) => ({ ...item, is_pin: on && postIdOf(item) === id }));
      void queryClient.invalidateQueries({ queryKey: ['threads', 'me'], exact: true });
      toast(on ? 'Pinned to your profile' : 'Unpinned');
    },
    onError: (error) => toast.error(errorText(error, "Couldn't change the pin")),
  }));
}

export function useReplyPermission(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  return createMutation(() => ({
    mutationFn: (choice: string) => updateReplyPermission(id, choice, auth.token!),
    onSuccess: (_, choice) => patchPost(queryClient, id, (item) => ({ ...item, reply_permission: choice })),
  }));
}
