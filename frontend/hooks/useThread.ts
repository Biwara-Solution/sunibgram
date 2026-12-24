'use client';

import { useQueryClient } from '@tanstack/react-query';
import { useMemo, useState } from 'react';
import { ApiError } from '@/lib/api';
import { getThreadChain, type HiddenPost, type ReplySort, type ThreadItem } from '@/lib/services/threads';
import { findPost } from '@/lib/threadCache';
import { usePostList } from './usePostList';

/**
 * An open post with what is around it. The first page from the server holds, in this order, the
 * posts it answers, the post, what its author added below it, and the first replies by others.
 */
export function useThreadChain(id: number, sort: ReplySort = 'top') {
  const queryClient = useQueryClient();
  const enabled = Number.isInteger(id) && id > 0;
  const top = usePostList(['thread-replies', id, 'top'], (params, token) => getThreadChain(id, 'top', params, token), { enabled });
  const recent = usePostList(['thread-replies', id, 'recent'], (params, token) => getThreadChain(id, 'recent', params, token), {
    enabled: enabled && sort === 'recent',
  });
  const query = sort === 'recent' ? recent : top;
  // From the list the reader came from, so the post is there before the server answers.
  const [known] = useState(() => findPost(queryClient, id));

  const first = top.data?.pages[0]?.data;
  const { post, ancestors } = useMemo(() => {
    const byId = new Map(first?.map((item) => [item.id, item]));
    const found = byId.get(id);
    const above: ThreadItem[] = [];
    let parent = found?.parent_id && byId.get(found.parent_id);
    while (parent) {
      above.unshift(parent);
      byId.delete(parent.id);
      parent = parent.parent_id && byId.get(parent.parent_id);
    }
    return { post: found, ancestors: above };
  }, [first, id]);

  const { chain, replies } = useMemo(() => {
    const seen = new Map<number, ThreadItem>();
    query.data?.pages.forEach((page) => page.data.forEach((item) => seen.has(item.id) || seen.set(item.id, item)));
    const all = [...seen.values()];
    // The author can answer their own post more than once: the oldest answer is the one that goes on.
    const chain: ThreadItem[] = [];
    const authorId = seen.get(id)?.author.id;
    for (let at = id; ; ) {
      const next = all
        .filter((item) => item.parent_id === at && item.author.id === authorId)
        .sort((a, b) => a.id - b.id)[0];
      if (!next) break;
      chain.push(next);
      at = next.id;
    }
    return { chain, replies: all.filter((item) => item.parent_id === id && item !== chain[0]) };
  }, [query.data, id]);

  const error = top.error instanceof ApiError ? top.error : undefined;
  return {
    query,
    /** Undefined while it loads, and when the reader may not open it. */
    post: post ?? (top.isError ? undefined : known),
    ancestors,
    chain,
    replies,
    /** The address is of a repost, which has no page of its own. */
    originalId: !post && first ? known?.original_thread_id ?? first.findLast((item) => item.parent_id === null)?.id : undefined,
    isGone: !enabled || error?.status === 404,
    hidden: (error?.body as { hidden?: HiddenPost } | undefined)?.hidden,
    failed: top.isError,
    retry: () => void top.refetch(),
  };
}
