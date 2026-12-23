'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { deleteThread, getThreadFeed, updateThread, type ThreadItem, type ThreadMutationParams } from '@/lib/services/threads';
import { addToCount, patchPost, postIdOf, removePost } from '@/lib/threadCache';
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
