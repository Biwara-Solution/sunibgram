'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
import {
  archiveThread,
  deleteThread,
  getThreadFeed,
  pinThread,
  updateReplyPermission,
  updateThread,
  type ThreadItem,
  type ThreadMutationParams,
} from '@/lib/services/threads';
import { addToCount, patchPost, patchPostsBy, postIdOf, removePost } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';

export function useEditPost(post: ThreadItem) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const id = postIdOf(post);

  return useMutation({
    mutationFn: async (params: ThreadMutationParams) => {
      await updateThread(id, params, token!);
      return getThreadFeed(id, token!);
    },
    onSuccess: (saved) =>
      patchPost(queryClient, id, (item) => ({
        ...item,
        content: saved.content,
        media: saved.media,
        poll: saved.poll,
        updated_at: saved.updated_at,
      })),
  });
}

export function useDeletePost(post: ThreadItem) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const id = postIdOf(post);

  return useMutation({
    mutationFn: () => deleteThread(id, token!),
    onSuccess: () => {
      if (post.parent_id) addToCount(queryClient, post.parent_id, 'comments', -1);
      removePost(queryClient, id);
    },
  });
}

/** Takes the reader's own post out of every list, for everyone, until they restore it. */
export function useArchivePost(post: ThreadItem) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const id = postIdOf(post);

  return useMutation({
    mutationFn: () => archiveThread(id, true, token!),
    onSuccess: () => {
      const putBack = removePost(queryClient, id);
      const reload = () => void queryClient.invalidateQueries({ queryKey: ['archive'] });
      reload();
      // The card is gone by then, so this does not use its hooks.
      const undo = () =>
        archiveThread(id, false, token!).then(
          () => {
            putBack();
            reload();
          },
          () => toast.error("Couldn't restore", { action: { label: 'Try again', onClick: undo } }),
        );
      toast('Post archived', { action: { label: 'Undo', onClick: undo } });
    },
    onError: (error) => toast.error(errorText(error, "Couldn't archive the post")),
  });
}

export function useRestorePost(post: ThreadItem) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: () => archiveThread(post.id, false, token!),
    onSuccess: () => {
      removePost(queryClient, post.id);
      // It is back at its old place, which can be on any page of these lists.
      for (const queryKey of [['threads', 'me'], ['user-media'], ['community'], ['bookmarks'], ['collections'], ['feeds'], ['likes']]) {
        void queryClient.invalidateQueries({ queryKey });
      }
    },
  });
}

/** Puts the reader's own post on top of their profile, in place of the one that was there. */
export function usePinPost(post: ThreadItem) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const id = postIdOf(post);
  const on = !post.is_pin;

  return useMutation({
    mutationFn: () => pinThread(id, on, token!),
    onSuccess: () => {
      patchPostsBy(queryClient, post.author.id, (item) => ({ ...item, is_pin: on && postIdOf(item) === id }));
      void queryClient.invalidateQueries({ queryKey: ['threads', 'me'], exact: true });
      toast(on ? 'Pinned to your profile' : 'Unpinned');
    },
    onError: (error) => toast.error(errorText(error, "Couldn't change the pin")),
  });
}

export function useReplyPermission(post: ThreadItem) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const id = postIdOf(post);

  return useMutation({
    mutationFn: (choice: string) => updateReplyPermission(id, choice, token!),
    onSuccess: (_, choice) => patchPost(queryClient, id, (item) => ({ ...item, reply_permission: choice })),
  });
}
