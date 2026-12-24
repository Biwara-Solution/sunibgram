import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { addToCount, postIdOf, removePost } from '#lib/features/posts/threadCache.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { deleteThread } from './api.ts';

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
