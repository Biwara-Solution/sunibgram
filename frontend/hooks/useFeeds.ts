'use client';

import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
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
} from '@/lib/services/feeds';
import { useAuthStore } from '@/stores/authStore';
import { reloadFromTop, usePostList } from './usePostList';

const listKey = ['feeds', 'list'];
const feedKey = (id: number) => ['feeds', 'open', id];
const postsKey = (id: number) => ['feeds', 'posts', id];

const useFeedList = () => {
  const token = useAuthStore((s) => s.token);
  return useQuery({ queryKey: listKey, queryFn: () => getFeeds(token!), enabled: !!token, staleTime: 5 * 60_000 });
};

export interface FeedLink {
  key: string;
  href: string;
  label: string;
}

/** Following, My faculty and the feeds the student made or added, in the order they chose. */
export function useFeedLinks(): FeedLink[] {
  const { data } = useFeedList();
  const links = [
    { key: 'following', href: '/following', label: 'Following' },
    { key: 'faculty', href: '/faculty', label: 'My faculty' },
    ...(data?.data ?? []).map((f) => ({ key: String(f.id), href: `/feeds/${f.id}`, label: f.name })),
  ];
  const place = ({ key }: FeedLink) => {
    const at = data?.order.indexOf(key) ?? -1;
    return at < 0 ? links.length : at;
  };
  return links.sort((a, b) => place(a) - place(b));
}

export function useFeed(id: number) {
  const token = useAuthStore((s) => s.token);
  return useQuery({ queryKey: feedKey(id), queryFn: () => getFeed(id, token!), enabled: !!token && id > 0 });
}

export const useFeedPosts = (id: number, enabled: boolean) =>
  usePostList(postsKey(id), (params, token) => getFeedPosts(id, params, token), { enabled });

/** Without an id it makes a new feed. Returns the id. */
export function useSaveFeed() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, ...input }: FeedInput & { id?: number }) => saveFeed(id, input, token!),
    onSuccess: ({ id }) => {
      reloadFromTop(queryClient, postsKey(id));
      void queryClient.invalidateQueries({ queryKey: listKey });
      return queryClient.invalidateQueries({ queryKey: feedKey(id) });
    },
  });
}

export function useDeleteFeed() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: number) => deleteFeed(id, token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: listKey }),
  });
}

/** Puts someone else's feed in the reader's list or takes it out. */
export function useAddFeed(id: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (on: boolean) => addFeed(id, on, token!),
    onSuccess: (_data, on) => {
      toast(on ? 'Added to your feeds' : 'Removed from your feeds');
      void queryClient.invalidateQueries({ queryKey: listKey });
      return queryClient.invalidateQueries({ queryKey: feedKey(id) });
    },
  });
}

export function useSaveFeedOrder() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (order: string[]) => saveFeedOrder(order, token!),
    onSuccess: (_data, order) =>
      queryClient.setQueryData<FeedList>(listKey, (feeds) => feeds && { ...feeds, order }),
  });
}
