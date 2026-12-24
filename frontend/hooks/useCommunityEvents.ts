'use client';

import { useMutation, useQuery, useQueryClient, type InfiniteData } from '@tanstack/react-query';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
import {
  addCommunityEventComment,
  createCommunityEvent,
  deleteCommunityEvent,
  deleteCommunityEventComment,
  editCommunityEventComment,
  getCommunityEvent,
  getCommunityEventComments,
  getCommunityEvents,
  pinCommunityEventComment,
  reactToCommunityEvent,
  updateCommunityEvent,
  type CommunityEvent,
  type CommunityEventComment,
  type CommunityEventFields,
} from '@/lib/services/communityEvents';
import type { FoundPage } from '@/lib/services/explore';
import { useAuthStore } from '@/stores/authStore';
import { usePostList } from './usePostList';

export function useCommunityEvents(communityId: number) {
  return usePostList(['community-events', communityId], (params, token) => getCommunityEvents(communityId, params, token));
}

export function useCommunityEvent(id: number) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['community-event', id],
    queryFn: () => getCommunityEvent(id, token!),
    enabled: !!token && id > 0,
  });
}

/** Creates an event in the community, or changes the one with this id. */
export function useSaveCommunityEvent(communityId: number, id?: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (fields: CommunityEventFields) =>
      id ? updateCommunityEvent(id, fields, token!) : createCommunityEvent(communityId, fields, token!),
    onSuccess: (event) => {
      void queryClient.invalidateQueries({ queryKey: ['community-event', event.id], exact: true });
      void queryClient.invalidateQueries({ queryKey: ['community-events', communityId] });
    },
  });
}

export function useDeleteCommunityEvent({ id, community_id }: CommunityEvent) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => deleteCommunityEvent(id, token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['community-events', community_id] }),
  });
}

/** Everyone has one reaction. The same one again takes it back. */
export function useReactToCommunityEvent({ id, my_reaction: mine }: CommunityEvent) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const key = ['community-event', id];
  return useMutation({
    mutationFn: (emoji: string) => reactToCommunityEvent(id, emoji, token!),
    onMutate: (emoji) => {
      const before = queryClient.getQueryData<CommunityEvent>(key);
      queryClient.setQueryData<CommunityEvent>(key, (old) => {
        if (!old) return old;
        const next = emoji === mine ? undefined : emoji;
        const counts = new Map(old.reaction_summary.map((r) => [r.emoji, r.count]));
        if (mine) counts.set(mine, (counts.get(mine) ?? 1) - 1);
        if (next) counts.set(next, (counts.get(next) ?? 0) + 1);
        const summary = [...counts].filter(([, count]) => count > 0).map(([e, count]) => ({ emoji: e, count }));
        return { ...old, my_reaction: next, reaction_summary: summary };
      });
      return before;
    },
    onError: (error, _emoji, before) => {
      queryClient.setQueryData(key, before);
      toast.error(errorText(error, "Couldn't react. Try again."));
    },
  });
}

export function useCommunityEventComments(id: number) {
  return usePostList(['community-event', id, 'comments'], (params, token) => getCommunityEventComments(id, params, token));
}

type Change = { add: string } | { edit: number; content: string } | { remove: number } | { pin: CommunityEventComment; on: boolean };

/** Everything that can happen to the comments. The list changes in place, so nobody loses their spot in it. */
export function useChangeComments(id: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const patch = (change: (comments: CommunityEventComment[], page: number) => CommunityEventComment[]) =>
    queryClient.setQueryData<InfiniteData<FoundPage<CommunityEventComment>>>(
      ['community-event', id, 'comments'],
      (old) => old && { ...old, pages: old.pages.map((page, i) => ({ ...page, data: change(page.data, i) })) },
    );
  const patchEvent = (change: (event: CommunityEvent) => Partial<CommunityEvent>) =>
    queryClient.setQueryData<CommunityEvent>(['community-event', id], (old) => old && { ...old, ...change(old) });

  return useMutation({
    mutationFn: async (change: Change): Promise<CommunityEventComment | undefined> => {
      if ('add' in change) return addCommunityEventComment(id, change.add, token!);
      if ('edit' in change) return editCommunityEventComment(id, change.edit, change.content, token!);
      if ('remove' in change) await deleteCommunityEventComment(id, change.remove, token!);
      else await pinCommunityEventComment(id, change.pin.id, change.on, token!);
    },
    onSuccess: (saved, change) => {
      if ('add' in change) {
        patch((list, page) => (page === 0 ? [saved!, ...list] : list));
        patchEvent((event) => ({ comment_count: event.comment_count + 1 }));
      } else if ('edit' in change) {
        patch((list) => list.map((c) => (c.id === change.edit ? saved! : c)));
        patchEvent(({ pinned_comment }) => (pinned_comment?.id === change.edit ? { pinned_comment: saved } : {}));
      } else if ('remove' in change) {
        patch((list) => list.filter((c) => c.id !== change.remove));
        patchEvent(({ pinned_comment, comment_count }) => ({
          comment_count: comment_count - 1,
          pinned_comment: pinned_comment?.id === change.remove ? null : pinned_comment,
        }));
      } else {
        patchEvent(() => ({ pinned_comment: change.on ? change.pin : null }));
      }
    },
  });
}
