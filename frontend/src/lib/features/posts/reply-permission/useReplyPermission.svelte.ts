import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { patchPost, postIdOf } from '#lib/features/posts/threadCache.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { updateReplyPermission } from './api.ts';

export function useReplyPermission(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  return createMutation(() => ({
    mutationFn: (choice: string) => updateReplyPermission(id, choice, auth.token!),
    onSuccess: (_, choice) => patchPost(queryClient, id, (item) => ({ ...item, reply_permission: choice })),
  }));
}
