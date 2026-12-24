import { useQueryClient, createQuery, createMutation } from '@tanstack/svelte-query';
import type { FeedList } from '#lib/features/feeds/feed.ts';
import { listKey } from '#lib/features/feeds/keys.ts';
import type { NavItem } from '#lib/features/navigation/navItems.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getFeeds, saveFeedOrder } from './api.ts';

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

export function useSaveFeedOrder() {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (order: string[]) => saveFeedOrder(order, auth.token!),
    onSuccess: (_data, order) => queryClient.setQueryData<FeedList>(listKey, (feeds) => feeds && { ...feeds, order }),
  }));
}
