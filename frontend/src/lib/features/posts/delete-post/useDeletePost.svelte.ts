import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { addToCount, postIdOf, removePost } from '#lib/features/posts/threadCache.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { deleteThread } from './api.ts';

/** `onDeleted` and the message come before the post leaves the lists: its card, and what waits there, is gone then. */
export function useDeletePost(post: () => ThreadItem, onDeleted?: () => void) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  return createMutation(() => ({
    mutationFn: () => deleteThread(id, auth.token!),
    onSuccess: () => {
      toast('Post deleted');
      onDeleted?.();
      const { parent_id } = post();
      if (parent_id) addToCount(queryClient, parent_id, 'comments', -1);
      removePost(queryClient, id);
    },
  }));
}
