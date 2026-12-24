import { useQueryClient, createQuery, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import type { NavItem } from '#lib/components/layout/navItems.ts';
import {
  addFeed,
  deleteFeed,
  getFeed,
  getFeedPosts,
  getFeeds,
  saveFeed,
  saveFeedOrder,
  type FeedInput,
  type FeedList,
} from '#lib/services/feeds.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { reloadFromTop, usePostList } from './usePostList.svelte.ts';

const listKey = ['feeds', 'list'];

const feedKey = (id: number) => ['feeds', 'open', id];

const postsKey = (id: number) => ['feeds', 'posts', id];

function useFeedList() {
  return createQuery(() => ({
    queryKey: listKey,
    queryFn: () => getFeeds(auth.token!),
    enabled: !!auth.token,
    staleTime: 5 * 60_000,
  }));
}

export interface FeedLink extends NavItem {
  key: string;
}

/** Following, My faculty and the feeds the student made or added, in the order they chose. */
export function useFeedLinks() {
  const feedListResult = useFeedList();
  const { data } = $derived(feedListResult);
  const links = $derived<FeedLink[]>([
    { key: 'following', href: '/following', label: 'Following', icon: 'UserCheck' },
    { key: 'faculty', href: '/faculty', label: 'My faculty', icon: 'GraduationCap' },
    ...(data?.data ?? []).map((f) => ({
      key: String(f.id),
      href: `/feeds/${f.id}`,
      label: f.name,
      icon: 'List' as const,
    })),
  ]);
  const place = ({ key }: FeedLink) => {
    const at = data?.order.indexOf(key) ?? -1;
    return at < 0 ? links.length : at;
  };
  return {
    get current() {
      return [...links].sort((a, b) => place(a) - place(b));
    },
  };
}

export function useFeed(id: () => number) {
  return createQuery(() => ({
    queryKey: feedKey(id()),
    queryFn: () => getFeed(id(), auth.token!),
    enabled: !!auth.token && id() > 0,
  }));
}

export function useFeedPosts(id: () => number, enabled: () => boolean) {
  return usePostList(
    () => postsKey(id()),
    (params, token) => getFeedPosts(id(), params, token),
    () => ({ enabled: enabled() }),
  );
}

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

export function useSaveFeedOrder() {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (order: string[]) => saveFeedOrder(order, auth.token!),
    onSuccess: (_data, order) => queryClient.setQueryData<FeedList>(listKey, (feeds) => feeds && { ...feeds, order }),
  }));
}
