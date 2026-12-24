import { useQueryClient, type InfiniteData, type QueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import {
  answerCommunityJoinRequest,
  banFromCommunity,
  cancelCommunityJoinRequest,
  createCommunity,
  deleteCommunity,
  joinCommunity,
  keepCommunityOnTop,
  leaveCommunity,
  liftCommunityBan,
  pinCommunityPost,
  removeCommunityMember,
  removeCommunityPost,
  requestToJoinCommunity,
  setCommunityRole,
  updateCommunity,
  type BannedPerson,
  type Community,
  type CommunityFields,
  type CommunityRole,
  type CommunityVisibility,
  type JoinRequest,
} from '#lib/services/communities.ts';
import type { FoundCommunity, FoundPage } from '#lib/services/explore.ts';
import type { ThreadItem } from '#lib/services/threads.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { addToCount, patchPost, postIdOf, removePost, takeOutOfCommunity } from '#lib/threadCache.ts';
import { toastError } from '#lib/toastError.ts';
import { joinedKey } from './useCommunities.svelte.ts';

/** The page of the community loads again. A list of communities does so when it opens, so no row moves under a finger. */
function refresh(queryClient: QueryClient, id: number) {
  void queryClient.invalidateQueries({ queryKey: ['community', id], exact: true });
  void queryClient.invalidateQueries({ queryKey: ['community', id, 'people'] });
  void queryClient.invalidateQueries({ queryKey: ['community', id, 'banned'] });
  void queryClient.invalidateQueries({ queryKey: ['communities'], refetchType: 'none' });
}

/** Joins, asks to join, or takes the question back. The button changes at once. */
export function useJoin(id: () => number, isPrivate: () => boolean, isRequested: () => boolean) {
  const queryClient = useQueryClient();
  const show = (isJoined: boolean, requested: boolean) => {
    queryClient.setQueriesData<InfiniteData<FoundPage<FoundCommunity>>>({ queryKey: ['communities'] }, (old) =>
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

/** Creates a community, or changes the one with this id. Gives back the id. */
export function useSaveCommunity(id: () => number | undefined = () => undefined) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async (fields: CommunityFields) => {
      const known = id();
      if (!known) return (await createCommunity(fields, auth.token!)).community_id;
      await updateCommunity(known, fields, auth.token!);
      return known;
    },
    onSuccess: (saved) => refresh(queryClient, saved),
  }));
}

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

export function useAnswerJoinRequest(id: () => number) {
  const queryClient = useQueryClient();
  const key = $derived(['community', id(), 'requests']);
  const mutation = createMutation(() => ({
    mutationFn: ({ person, accept }: { person: JoinRequest; accept: boolean }) =>
      answerCommunityJoinRequest(id(), person.user_id, accept, auth.token!),
    onMutate: ({ person }) =>
      queryClient.setQueryData<{ data: JoinRequest[] }>(
        key,
        (old) => old && { data: old.data.filter((other) => other.user_id !== person.user_id) },
      ),
    onSuccess: (_data, { person, accept }) => {
      if (accept) toast(`${person.username} joined`);
      refresh(queryClient, id());
      void queryClient.invalidateQueries({ queryKey: ['activity', 'list'], refetchType: 'none' });
    },
    onError: (error, answer) => {
      void queryClient.invalidateQueries({ queryKey: key });
      toastError(error, "Couldn't save your answer.", () => mutation.mutate(answer));
    },
  }));
  return mutation;
}

/** Gives a member another role, or removes them when there is no role. */
export function useChangeMember(id: () => number) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ userId, role }: { userId: number; role?: CommunityRole }) =>
      role ? setCommunityRole(id(), userId, role, auth.token!) : removeCommunityMember(id(), userId, auth.token!),
    onSuccess: () => refresh(queryClient, id()),
  }));
}

export function useBan(id: () => number) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ userId, reason }: { userId: number; reason: string }) =>
      banFromCommunity(id(), userId, reason, auth.token!),
    onSuccess: () => {
      refresh(queryClient, id());
      void queryClient.invalidateQueries({ queryKey: ['community', id(), 'requests'] });
    },
  }));
}

export function useLiftBan(id: () => number) {
  const queryClient = useQueryClient();
  const banAgainMutation = createMutation(() => ({
    mutationFn: ({ user_id, reason }: BannedPerson) => banFromCommunity(id(), user_id, reason, auth.token!),
    onSuccess: () => refresh(queryClient, id()),
    onError: (error, person) => toastError(error, "Couldn't ban them again.", () => banAgainMutation.mutate(person)),
  }));
  const mutation = createMutation(() => ({
    mutationFn: ({ user_id }: BannedPerson) => liftCommunityBan(id(), user_id, auth.token!),
    onSuccess: (_data, person) => {
      refresh(queryClient, id());
      toast('Ban lifted', { action: { label: 'Undo', onClick: () => banAgainMutation.mutate(person) } });
    },
    onError: (error, person) => {
      refresh(queryClient, id());
      toastError(error, "Couldn't lift the ban.", () => mutation.mutate(person));
    },
  }));
  return mutation;
}

export function useKeepOnTop(id: () => number) {
  const queryClient = useQueryClient();
  const mutation = createMutation(() => ({
    mutationFn: (on: boolean) => keepCommunityOnTop(id(), on, auth.token!),
    onSuccess: (_data, on) => {
      void queryClient.invalidateQueries({ queryKey: joinedKey });
      toast(on ? 'On top of your communities' : 'Not on top any more');
    },
    onError: (error, on) => toastError(error, "Couldn't change your list.", () => mutation.mutate(on)),
  }));
  return mutation;
}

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

/** True when the post itself goes away. A post of a public community stays on its author's profile. */
export function isDeletedWithCommunity(post: ThreadItem, visibility: CommunityVisibility): boolean {
  return visibility === 'PRIVATE' || !!post.parent_id;
}

export function useRemoveCommunityPost(post: () => ThreadItem, visibility: () => CommunityVisibility) {
  const queryClient = useQueryClient();
  const communityId = $derived(post().community?.id ?? 0);
  const id = $derived(postIdOf(post()));
  return createMutation(() => ({
    mutationFn: () => removeCommunityPost(communityId, id, auth.token!),
    onSuccess: () => {
      if (!isDeletedWithCommunity(post(), visibility())) {
        takeOutOfCommunity(queryClient, id, communityId);
        return;
      }
      const { parent_id } = post();
      if (parent_id) addToCount(queryClient, parent_id, 'comments', -1);
      removePost(queryClient, id);
    },
  }));
}
