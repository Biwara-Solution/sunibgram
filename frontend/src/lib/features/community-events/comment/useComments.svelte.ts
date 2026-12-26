import { useQueryClient, createMutation, type InfiniteData } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import type { CommunityEvent, CommunityEventComment } from '#lib/features/community-events/event.ts';
import type { ListPage } from '#lib/platform/lists/cursor.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { sendOnce } from '#lib/platform/api/sendOnce.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import {
  addCommunityEventComment,
  deleteCommunityEventComment,
  editCommunityEventComment,
  getCommunityEventComments,
  pinCommunityEventComment,
} from './api.ts';

export function useCommunityEventComments(id: () => number) {
  return usePages(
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
  const once = sendOnce();
  const patch = (change: (comments: CommunityEventComment[], page: number) => CommunityEventComment[]) =>
    queryClient.setQueryData<InfiniteData<ListPage<CommunityEventComment>>>(
      ['community-event', id(), 'comments'],
      (old) => old && { ...old, pages: old.pages.map((page, i) => ({ ...page, data: change(page.data, i) })) },
    );
  const patchEvent = (change: (event: CommunityEvent) => Partial<CommunityEvent>) =>
    queryClient.setQueryData<CommunityEvent>(['community-event', id()], (old) => old && { ...old, ...change(old) });
  return createMutation(() => ({
    mutationFn: async (change: Change): Promise<CommunityEventComment | undefined> => {
      if ('add' in change) {
        return once([id(), change.add], (key) => addCommunityEventComment(id(), change.add, auth.token!, key));
      }
      if ('edit' in change) return editCommunityEventComment(id(), change.edit, change.content, auth.token!);
      if ('remove' in change) await deleteCommunityEventComment(id(), change.remove, auth.token!);
      else await pinCommunityEventComment(id(), change.pin.id, change.on, auth.token!);
    },
    // The messages are here, because a comment that leaves the page takes its own callbacks with it.
    onSuccess: (saved, change) => {
      if ('add' in change) {
        // The server answers with only the number when it cannot read the comment back.
        if (saved!.author) patch((list, page) => (page === 0 ? [saved!, ...list.filter((c) => c.id !== saved!.id)] : list));
        else void queryClient.invalidateQueries({ queryKey: ['community-event', id(), 'comments'] });
        patchEvent((event) => ({ comment_count: event.comment_count + 1 }));
      } else if ('edit' in change) {
        patch((list) => list.map((c) => (c.id === change.edit ? saved! : c)));
        patchEvent(({ pinned_comment }) => (pinned_comment?.id === change.edit ? { pinned_comment: saved } : {}));
      } else if ('remove' in change) {
        toast('Comment deleted');
        patch((list) => list.filter((c) => c.id !== change.remove));
        patchEvent(({ pinned_comment, comment_count }) => ({
          comment_count: comment_count - 1,
          pinned_comment: pinned_comment?.id === change.remove ? null : pinned_comment,
        }));
      } else {
        toast(change.on ? 'Pinned' : 'Unpinned');
        patchEvent(() => ({ pinned_comment: change.on ? change.pin : null }));
      }
    },
  }));
}
