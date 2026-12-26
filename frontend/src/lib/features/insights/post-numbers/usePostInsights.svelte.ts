import { useQueryClient, createQuery } from '@tanstack/svelte-query';
import { getThreadFeed } from '#lib/features/posts/show-post/api.ts';
import { findPost } from '#lib/features/posts/threadCache.ts';
import { ApiError } from '#lib/platform/api/api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getPostInsights } from './api.ts';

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
      return (post.isError && !post.data) || (numbers.isError && !numbers.data);
    },
    retry: () => {
      void post.refetch();
      void numbers.refetch();
    },
  };
}
