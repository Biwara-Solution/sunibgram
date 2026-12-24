import { keepPreviousData, useQueryClient, createQuery } from '@tanstack/svelte-query';
import { ApiError } from '#lib/api.ts';
import { getInsights, getPostInsights } from '#lib/services/insights.ts';
import { getThreadFeed } from '#lib/services/threads.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { findPost } from '#lib/threadCache.ts';

export function useInsights(days: () => number) {
  return createQuery(() => ({
    queryKey: ['insights', days()],
    queryFn: () => getInsights(days(), auth.token!),
    enabled: !!auth.token,
    placeholderData: keepPreviousData,
  }));
}

/** One post of the reader with its numbers. */
export function usePostInsights(id: () => number) {
  const queryClient = useQueryClient();
  const enabled = $derived(!!auth.token && Number.isInteger(id()) && id() > 0);
  const post = createQuery(() => ({
    queryKey: ['threads', 'one', id()],
    queryFn: () => getThreadFeed(id(), auth.token!),
    initialData: () => findPost(queryClient, id()),
    enabled,
  }));
  const numbers = createQuery(() => ({
    queryKey: ['insights', 'post', id()],
    queryFn: () => getPostInsights(id(), auth.token!),
    enabled,
  }));
  const status = $derived(numbers.error instanceof ApiError ? numbers.error.status : undefined);
  return {
    get post() {
      return post.data;
    },
    get numbers() {
      return numbers.data;
    },
    get isGone() {
      return !(id() > 0) || status === 404;
    },
    get isForbidden() {
      return status === 403;
    },
    get failed() {
      return post.isError || numbers.isError;
    },
    retry: () => {
      void post.refetch();
      void numbers.refetch();
    },
  };
}
