import { useQueryClient } from '@tanstack/svelte-query';

/** Goes to the top of For you. A new order is made only when new posts are waiting. */
export function useFeedFromTop() {
  const queryClient = useQueryClient();
  return () => {
    window.scrollTo({ top: 0 });
    const waiting = queryClient
      .getQueriesData<{ count: number }>({ queryKey: ['threads', 'feed', 'new-count'] })
      .some(([, data]) => (data?.count ?? 0) > 0);
    if (waiting) void queryClient.resetQueries({ queryKey: ['threads', 'feed'], exact: true });
  };
}
