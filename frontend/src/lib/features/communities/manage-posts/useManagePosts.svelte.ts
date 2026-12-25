import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import type { CommunityVisibility } from '#lib/features/communities/community.ts';
import { isDeletedWithCommunity } from '#lib/features/communities/delete-community/useDeleteCommunity.svelte.ts';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { addToCount, patchPost, postIdOf, removePost, takeOutOfCommunity } from '#lib/features/posts/threadCache.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { pinCommunityPost, removeCommunityPost } from './api.ts';

export function usePinCommunityPost(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const communityId = $derived(post().community?.id ?? 0);
  const id = $derived(postIdOf(post()));
  const on = $derived(!post().pinned_by_admin);
  return createMutation(() => ({
    mutationFn: () => pinCommunityPost(communityId, id, on, auth.token!),
    onSuccess: () => {
      patchPost(queryClient, id, (item) => ({ ...item, pinned_by_admin: on }));
      void queryClient.invalidateQueries({ queryKey: ['community', communityId, 'threads'] });
      toast(on ? 'Pinned in the community' : 'Unpinned');
    },
    onError: (error) => toastError(error, "Couldn't change the pin."),
  }));
}

export function useRemoveCommunityPost(
  post: () => ThreadItem,
  visibility: () => CommunityVisibility,
  onDeleted?: () => void,
) {
  const queryClient = useQueryClient();
  const communityId = $derived(post().community?.id ?? 0);
  const id = $derived(postIdOf(post()));
  return createMutation(() => ({
    mutationFn: () => removeCommunityPost(communityId, id, auth.token!),
    onSuccess: () => {
      toast('Removed from the community');
      if (!isDeletedWithCommunity(post(), visibility())) {
        takeOutOfCommunity(queryClient, id, communityId);
        return;
      }
      onDeleted?.();
      const { parent_id } = post();
      if (parent_id) addToCount(queryClient, parent_id, 'comments', -1);
      removePost(queryClient, id);
    },
  }));
}
