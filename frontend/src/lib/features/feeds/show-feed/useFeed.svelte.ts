import { createQuery } from '@tanstack/svelte-query';
import { feedKey, postsKey } from '#lib/features/feeds/keys.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getFeed, getFeedPosts } from './api.ts';

export function useFeed(id: () => number) {
  return createQuery(() => ({
    queryKey: feedKey(id()),
    queryFn: () => getFeed(id(), auth.token!),
    enabled: !!auth.token && id() > 0,
  }));
}

export function useFeedPosts(id: () => number, enabled: () => boolean) {
  return usePages(
    () => postsKey(id()),
    (params, token) => getFeedPosts(id(), params, token),
    () => ({ enabled: enabled() }),
  );
}
