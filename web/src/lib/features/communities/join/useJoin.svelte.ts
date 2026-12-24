import { useQueryClient, createMutation, type InfiniteData } from '@tanstack/svelte-query';
import type { Community } from '#lib/features/communities/community.ts';
import { refresh } from '#lib/features/communities/refresh.ts';
import type { FoundCommunity } from '#lib/features/explore/found.ts';
import type { ListPage } from '#lib/platform/lists/cursor.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { cancelCommunityJoinRequest, joinCommunity, leaveCommunity, requestToJoinCommunity } from './api.ts';

/** Joins, asks to join, or takes the question back. The button changes at once. */
export function useJoin(id: () => number, isPrivate: () => boolean, isRequested: () => boolean) {
  const queryClient = useQueryClient();
  const show = (isJoined: boolean, requested: boolean) => {
    queryClient.setQueriesData<InfiniteData<ListPage<FoundCommunity>>>({ queryKey: ['communities'] }, (old) =>
      old?.pages
        ? {
            ...old,
            pages: old.pages.map((page) => ({
              ...page,
              data: page.data.map((c) =>
                c.community_id === id() ? { ...c, is_join: isJoined, is_requested: requested } : c,
              ),
            })),
          }
        : old,
    );
    queryClient.setQueryData<Community>(
      ['community', id()],
      (old) => old && { ...old, role: isJoined ? 'MEMBER' : '', is_requested: requested },
    );
  };
  const mutation = createMutation(() => ({
    mutationFn: () => {
      if (!isPrivate()) return joinCommunity(id(), auth.token!);
      return isRequested() ? cancelCommunityJoinRequest(id(), auth.token!) : requestToJoinCommunity(id(), auth.token!);
    },
    onMutate: () => show(!isPrivate(), isPrivate() && !isRequested()),
    onError: (error) => {
      show(false, isRequested());
      toastError(error, isRequested() ? "Couldn't cancel the request." : "Couldn't join.", () => mutation.mutate());
    },
    onSettled: () => refresh(queryClient, id()),
  }));
  return mutation;
}

export function useLeaveCommunity(options: () => Community) {
  const { community_id: id, visibility } = $derived(options());
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => leaveCommunity(id, auth.token!),
    onSuccess: () => {
      queryClient.setQueryData<Community>(['community', id], (old) => old && { ...old, role: '' });
      if (visibility === 'PRIVATE') queryClient.removeQueries({ queryKey: ['community', id, 'threads'] });
      refresh(queryClient, id);
    },
  }));
}
