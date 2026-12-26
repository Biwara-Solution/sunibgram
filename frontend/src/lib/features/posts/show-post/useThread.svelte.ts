import { useQueryClient } from '@tanstack/svelte-query';
import { untrack } from 'svelte';
import { ApiError } from '#lib/platform/api/api.ts';
import { getThreadChain, type ReplySort } from './api.ts';
import type { HiddenPost, ThreadItem } from '#lib/features/posts/post.ts';
import { findPost } from '#lib/features/posts/threadCache.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';

/**
 * An open post with what is around it. The first page from the server holds, in this order, the
 * posts it answers, the post, what its author added below it, and the first replies by others.
 */
export function useThreadChain(id: () => number, sort: () => ReplySort = () => 'top') {
  const queryClient = useQueryClient();
  const enabled = $derived(Number.isInteger(id()) && id() > 0);
  const top = usePages(
    () => ['thread-replies', id(), 'top'],
    (params, token) => getThreadChain(id(), 'top', params, token),
    () => ({ enabled }),
  );
  const recent = usePages(
    () => ['thread-replies', id(), 'recent'],
    (params, token) => getThreadChain(id(), 'recent', params, token),
    () => ({
      enabled: enabled && sort() === 'recent',
    }),
  );
  const query = $derived(sort() === 'recent' ? recent : top);
  // From the list the reader came from, so the post is there before the server answers.
  const known = untrack(() => findPost(queryClient, id()));
  const first = $derived(top.data?.pages[0]?.data);
  const { post, ancestors } = $derived.by(() => {
    const byId = new Map(first?.map((item) => [item.id, item]));
    const found = byId.get(id());
    const above: ThreadItem[] = [];
    let parent = found?.parent_id && byId.get(found.parent_id);
    while (parent) {
      above.unshift(parent);
      byId.delete(parent.id);
      parent = parent.parent_id && byId.get(parent.parent_id);
    }
    return { post: found, ancestors: above };
  });
  const { chain, replies } = $derived.by(() => {
    const seen = new Map<number, ThreadItem>();
    query.data?.pages.forEach((page) => page.data.forEach((item) => seen.has(item.id) || seen.set(item.id, item)));
    const all = [...seen.values()];
    // The author can answer their own post more than once: the oldest answer is the one that goes on.
    const chain: ThreadItem[] = [];
    const authorId = seen.get(id())?.author.id;
    for (let at = id(); ;) {
      const next = all
        .filter((item) => item.parent_id === at && item.author.id === authorId)
        .sort((a, b) => a.id - b.id)[0];
      if (!next) break;
      chain.push(next);
      at = next.id;
    }
    return { chain, replies: all.filter((item) => item.parent_id === id() && item !== chain[0]) };
  });
  const error = $derived(top.error instanceof ApiError ? top.error : undefined);
  return {
    get query() {
      return query;
    },
    get post() {
      return post ?? known;
    },
    get ancestors() {
      return ancestors;
    },
    get chain() {
      return chain;
    },
    get replies() {
      return replies;
    },
    get originalId() {
      return !post && first
        ? (known?.original_thread_id ?? first.findLast((item) => item.parent_id === null)?.id)
        : undefined;
    },
    get isGone() {
      return !enabled || error?.status === 404;
    },
    get hidden() {
      return (error?.body as { hidden?: HiddenPost } | undefined)?.hidden;
    },
    /** Only when there is nothing to show. A page that fails later must not take away the post, or a reply that is being written. */
    get failed() {
      return top.isError && !top.data && !known;
    },
    retry: () => void top.refetch(),
  };
}
