import { createQuery } from '@tanstack/svelte-query';
import { getFeedNewCount } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';

const POLL_INTERVAL_MS = 180_000;

// Polls the "new posts" count for the For You feed. `sinceId` comes with the first page;
// `active` gates polling to when the For You tab is showing.
export function useFeedNewCount(sinceId: () => number, active: () => boolean) {
  const query = createQuery(() => ({
    queryKey: ['threads', 'feed', 'new-count', sinceId()],
    queryFn: () => {
      if (!auth.token) throw new Error('Authentication token is required to fetch the feed count.');
      return getFeedNewCount(sinceId(), auth.token);
    },
    enabled: active() && Boolean(auth.token) && sinceId() > 0,
    refetchInterval: POLL_INTERVAL_MS,
    refetchIntervalInBackground: false,
    retry: false,
  }));
  return {
    get current() {
      return query.data?.count ?? 0;
    },
  };
}
