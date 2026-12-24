import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { CommunityVisibility } from '#lib/features/communities/community.ts';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { deleteCommunity } from './api.ts';

export function useDeleteCommunity(id: () => number) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => deleteCommunity(id(), auth.token!),
    onSuccess: () => {
      // Its posts are gone, so every list loads again when it opens.
      void queryClient.invalidateQueries({ refetchType: 'none' });
      queryClient.removeQueries({ queryKey: ['community', id()], type: 'inactive' });
    },
  }));
}

/** True when the post itself goes away. A post of a public community stays on its author's profile. */
export function isDeletedWithCommunity(post: ThreadItem, visibility: CommunityVisibility): boolean {
  return visibility === 'PRIVATE' || !!post.parent_id;
}
