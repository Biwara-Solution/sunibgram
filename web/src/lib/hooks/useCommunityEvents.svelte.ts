import { useQueryClient, type InfiniteData, createQuery, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import { errorText } from '#lib/errorText.ts';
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
} from '#lib/services/communityEvents.ts';
import type { FoundPage } from '#lib/services/explore.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { usePostList } from './usePostList.svelte.ts';

export function useCommunityEvents(communityId: () => number) {
  return usePostList(
    () => ['community-events', communityId()],
    (params, token) => getCommunityEvents(communityId(), params, token),
  );
}

export function useCommunityEvent(id: () => number) {
  return createQuery(() => ({
    queryKey: ['community-event', id()],
    queryFn: () => getCommunityEvent(id(), auth.token!),
    enabled: !!auth.token && id() > 0,
  }));
}

/** Creates an event in the community, or changes the one with this id. */
export function useSaveCommunityEvent(communityId: () => number, id: () => number | undefined = () => undefined) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (fields: CommunityEventFields) => {
      const known = id();
      if (known) return updateCommunityEvent(known, fields, auth.token!);
      return createCommunityEvent(communityId(), fields, auth.token!);
    },
    onSuccess: (event) => {
      void queryClient.invalidateQueries({ queryKey: ['community-event', event.id], exact: true });
      void queryClient.invalidateQueries({ queryKey: ['community-events', communityId()] });
    },
  }));
}

export function useDeleteCommunityEvent(options: () => CommunityEvent) {
  const { id, community_id } = $derived(options());
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => deleteCommunityEvent(id, auth.token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['community-events', community_id] }),
  }));
}

/** Everyone has one reaction. The same one again takes it back. */
export function useReactToCommunityEvent(options: () => CommunityEvent) {
  const { id, my_reaction: mine } = $derived(options());
  const queryClient = useQueryClient();
  const key = $derived(['community-event', id]);
  return createMutation(() => ({
    mutationFn: (emoji: string) => reactToCommunityEvent(id, emoji, auth.token!),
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
  }));
}

export function useCommunityEventComments(id: () => number) {
  return usePostList(
    () => ['community-event', id(), 'comments'],
    (params, token) => getCommunityEventComments(id(), params, token),
  );
}

type Change =
  | { add: string }
  | { edit: number; content: string }
  | { remove: number }
  | { pin: CommunityEventComment; on: boolean };

/** Everything that can happen to the comments. The list changes in place, so nobody loses their spot in it. */
export function useChangeComments(id: () => number) {
  const queryClient = useQueryClient();
  const patch = (change: (comments: CommunityEventComment[], page: number) => CommunityEventComment[]) =>
    queryClient.setQueryData<InfiniteData<FoundPage<CommunityEventComment>>>(
      ['community-event', id(), 'comments'],
      (old) => old && { ...old, pages: old.pages.map((page, i) => ({ ...page, data: change(page.data, i) })) },
    );
  const patchEvent = (change: (event: CommunityEvent) => Partial<CommunityEvent>) =>
    queryClient.setQueryData<CommunityEvent>(['community-event', id()], (old) => old && { ...old, ...change(old) });
  return createMutation(() => ({
    mutationFn: async (change: Change): Promise<CommunityEventComment | undefined> => {
      if ('add' in change) return addCommunityEventComment(id(), change.add, auth.token!);
      if ('edit' in change) return editCommunityEventComment(id(), change.edit, change.content, auth.token!);
      if ('remove' in change) await deleteCommunityEventComment(id(), change.remove, auth.token!);
      else await pinCommunityEventComment(id(), change.pin.id, change.on, auth.token!);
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
  }));
}
