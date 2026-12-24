import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import type { FeedInput } from '#lib/features/feeds/feed.ts';
import { postsKey, listKey, feedKey } from '#lib/features/feeds/keys.ts';
import { reloadFromTop } from '#lib/platform/lists/usePages.svelte.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { addFeed, deleteFeed, saveFeed } from './api.ts';

/** Without an id it makes a new feed. Returns the id. */
export function useSaveFeed() {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ id, ...input }: FeedInput & { id?: number }) => saveFeed(id, input, auth.token!),
    onSuccess: ({ id }) => {
      reloadFromTop(queryClient, postsKey(id));
      void queryClient.invalidateQueries({ queryKey: listKey });
      return queryClient.invalidateQueries({ queryKey: feedKey(id) });
    },
  }));
}

export function useDeleteFeed() {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (id: number) => deleteFeed(id, auth.token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: listKey }),
  }));
}

/** Puts someone else's feed in the reader's list or takes it out. */
export function useAddFeed(id: () => number) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (on: boolean) => addFeed(id(), on, auth.token!),
    onSuccess: (_data, on) => {
      toast(on ? 'Added to your feeds' : 'Removed from your feeds');
      void queryClient.invalidateQueries({ queryKey: listKey });
      return queryClient.invalidateQueries({ queryKey: feedKey(id()) });
    },
  }));
}
