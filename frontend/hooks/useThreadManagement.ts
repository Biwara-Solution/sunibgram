'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
import {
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
