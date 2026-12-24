'use client';

import { useMutation, useQueryClient, type InfiniteData, type QueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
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
} from '@/lib/services/communities';
import type { FoundCommunity, FoundPage } from '@/lib/services/explore';
import type { ThreadItem } from '@/lib/services/threads';
import { addToCount, patchPost, postIdOf, removePost, takeOutOfCommunity } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';
import { joinedKey } from './useCommunities';

/** The page of the community loads again. A list of communities does so when it opens, so no row moves under a finger. */
function refresh(queryClient: QueryClient, id: number) {
  void queryClient.invalidateQueries({ queryKey: ['community', id], exact: true });
  void queryClient.invalidateQueries({ queryKey: ['community', id, 'people'] });
  void queryClient.invalidateQueries({ queryKey: ['community', id, 'banned'] });
  void queryClient.invalidateQueries({ queryKey: ['communities'], refetchType: 'none' });
}

/** Joins, asks to join, or takes the question back. The button changes at once. */
export function useJoin(id: number, isPrivate: boolean, isRequested: boolean) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const show = (isJoined: boolean, requested: boolean) => {
    queryClient.setQueriesData<InfiniteData<FoundPage<FoundCommunity>>>({ queryKey: ['communities'] }, (old) =>
      old?.pages
        ? {
            ...old,
            pages: old.pages.map((page) => ({
              ...page,
              data: page.data.map((c) => (c.community_id === id ? { ...c, is_join: isJoined, is_requested: requested } : c)),
            })),
          }
        : old,
    );
    queryClient.setQueryData<Community>(
      ['community', id],
      (old) => old && { ...old, role: isJoined ? 'MEMBER' : '', is_requested: requested },
    );
  };
  return useMutation({
    mutationFn: () => {
      if (!isPrivate) return joinCommunity(id, token!);
      return isRequested ? cancelCommunityJoinRequest(id, token!) : requestToJoinCommunity(id, token!);
    },
    onMutate: () => show(!isPrivate, isPrivate && !isRequested),
    onError: (error) => {
      show(false, isRequested);
      toast.error(errorText(error, isRequested ? "Couldn't cancel the request. Try again." : "Couldn't join. Try again."));
    },
    onSettled: () => refresh(queryClient, id),
  });
}

export function useLeaveCommunity({ community_id: id, visibility }: Community) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => leaveCommunity(id, token!),
    onSuccess: () => {
      queryClient.setQueryData<Community>(['community', id], (old) => old && { ...old, role: '' });
      if (visibility === 'PRIVATE') queryClient.removeQueries({ queryKey: ['community', id, 'threads'] });
      refresh(queryClient, id);
    },
  });
}

/** Creates a community, or changes the one with this id. Gives back the id. */
export function useSaveCommunity(id?: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (fields: CommunityFields) => {
      if (!id) return (await createCommunity(fields, token!)).community_id;
      await updateCommunity(id, fields, token!);
      return id;
    },
    onSuccess: (saved) => refresh(queryClient, saved),
  });
}

export function useDeleteCommunity(id: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => deleteCommunity(id, token!),
    onSuccess: () => {
      // Its posts are gone, so every list loads again when it opens.
      void queryClient.invalidateQueries({ refetchType: 'none' });
      queryClient.removeQueries({ queryKey: ['community', id], type: 'inactive' });
    },
  });
}

export function useAnswerJoinRequest(id: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const key = ['community', id, 'requests'];
  return useMutation({
    mutationFn: ({ person, accept }: { person: JoinRequest; accept: boolean }) =>
      answerCommunityJoinRequest(id, person.user_id, accept, token!),
    onMutate: ({ person }) =>
      queryClient.setQueryData<{ data: JoinRequest[] }>(
        key,
        (old) => old && { data: old.data.filter((other) => other.user_id !== person.user_id) },
      ),
    onSuccess: (_data, { person, accept }) => {
      if (accept) toast(`${person.username} joined`);
      refresh(queryClient, id);
      void queryClient.invalidateQueries({ queryKey: ['activity', 'list'], refetchType: 'none' });
    },
    onError: (error) => {
      void queryClient.invalidateQueries({ queryKey: key });
      toast.error(errorText(error, "Couldn't save your answer. Try again."));
    },
  });
}

/** Gives a member another role, or removes them when there is no role. */
export function useChangeMember(id: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ userId, role }: { userId: number; role?: CommunityRole }) =>
      role ? setCommunityRole(id, userId, role, token!) : removeCommunityMember(id, userId, token!),
    onSuccess: () => refresh(queryClient, id),
  });
}

export function useBan(id: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ userId, reason }: { userId: number; reason: string }) => banFromCommunity(id, userId, reason, token!),
    onSuccess: () => {
      refresh(queryClient, id);
      void queryClient.invalidateQueries({ queryKey: ['community', id, 'requests'] });
    },
  });
}

export function useLiftBan(id: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const { mutate: banAgain } = useMutation({
    mutationFn: ({ user_id, reason }: BannedPerson) => banFromCommunity(id, user_id, reason, token!),
    onSuccess: () => refresh(queryClient, id),
    onError: (error) => toast.error(errorText(error, "Couldn't ban them again. Try again.")),
  });
  return useMutation({
    mutationFn: ({ user_id }: BannedPerson) => liftCommunityBan(id, user_id, token!),
    onSuccess: (_data, person) => {
      refresh(queryClient, id);
      toast('Ban lifted', { action: { label: 'Undo', onClick: () => banAgain(person) } });
    },
    onError: (error) => {
      refresh(queryClient, id);
      toast.error(errorText(error, "Couldn't lift the ban. Try again."));
    },
  });
}

export function useKeepOnTop(id: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (on: boolean) => keepCommunityOnTop(id, on, token!),
    onSuccess: (_data, on) => {
      void queryClient.invalidateQueries({ queryKey: joinedKey });
      toast(on ? 'On top of your communities' : 'Not on top any more');
    },
    onError: (error) => toast.error(errorText(error, "Couldn't change your list. Try again.")),
  });
}

export function usePinCommunityPost(post: ThreadItem) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const communityId = post.community?.id ?? 0;
  const id = postIdOf(post);
  const on = !post.pinned_by_admin;
  return useMutation({
    mutationFn: () => pinCommunityPost(communityId, id, on, token!),
    onSuccess: () => {
      patchPost(queryClient, id, (item) => ({ ...item, pinned_by_admin: on }));
      void queryClient.invalidateQueries({ queryKey: ['community', communityId, 'threads'] });
      toast(on ? 'Pinned in the community' : 'Unpinned');
    },
    onError: (error) => toast.error(errorText(error, "Couldn't change the pin")),
  });
}

/** True when the post itself goes away. A post of a public community stays on its author's profile. */
export function isDeletedWithCommunity(post: ThreadItem, visibility: CommunityVisibility): boolean {
  return visibility === 'PRIVATE' || !!post.parent_id;
}

export function useRemoveCommunityPost(post: ThreadItem, visibility: CommunityVisibility) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const communityId = post.community?.id ?? 0;
  const id = postIdOf(post);
  return useMutation({
    mutationFn: () => removeCommunityPost(communityId, id, token!),
    onSuccess: () => {
      if (!isDeletedWithCommunity(post, visibility)) {
        takeOutOfCommunity(queryClient, id, communityId);
        return;
      }
      if (post.parent_id) addToCount(queryClient, post.parent_id, 'comments', -1);
      removePost(queryClient, id);
    },
  });
}
