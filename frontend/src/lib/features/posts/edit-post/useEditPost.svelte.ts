import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import type { ThreadMutationParams } from '#lib/features/posts/postForm.ts';
import { getThreadFeed } from '#lib/features/posts/show-post/api.ts';
import { patchPost, postIdOf } from '#lib/features/posts/threadCache.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { updateThread } from './api.ts';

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
