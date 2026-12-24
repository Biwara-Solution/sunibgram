'use client';

import { onlineManager } from '@tanstack/react-query';
import { useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore, type ReactNode } from 'react';
import { PostCard, type PostCardProps } from '@/components/post/PostCard';
import { PostSkeleton, PostSkeletons } from '@/components/post/PostSkeleton';
import { AlertTriangle } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import type { PostListQuery } from '@/hooks/usePostList';
import { cameBack } from '@/lib/cameBack';
import { watchFar } from '@/lib/farPosts';
import { watchPlace } from '@/lib/listPlaces';
import { watchPost } from '@/lib/seenPosts';
import type { ViewPlace } from '@/lib/services/insights';
import type { ThreadItem } from '@/lib/services/threads';

/** Where the reader was in each list: the first post on the screen, and how far it had moved up. */
const places = new Map<string, { post: string; top: number }>();

function useOnline() {
  return useSyncExternalStore(
    (onChange) => onlineManager.subscribe(onChange),
    () => onlineManager.isOnline(),
    () => true,
  );
}

function Slot({ id, seenIn, children }: { id: number; seenIn?: ViewPlace; children: ReactNode }) {
  const ref = useRef<HTMLLIElement>(null);
  /** Set while the post is far away: the height it had. */
  const [away, setAway] = useState<number>();
  useEffect(() => (seenIn && ref.current ? watchPost(ref.current, seenIn) : undefined), [seenIn, id]);
  useEffect(() => (ref.current ? watchFar(ref.current, setAway) : undefined), []);
  return (
    <li
      ref={ref}
      className="post-slot"
      data-post-id={id}
      style={away === undefined ? undefined : { height: away, contentVisibility: 'visible' }}
      // Opened text must not close again behind the reader's back.
      onClickCapture={(e) => {
        if ((e.target as HTMLElement).closest('.post-more')) e.currentTarget.dataset.keep = 'true';
      }}
    >
      {away === undefined && children}
    </li>
  );
}

interface PostListProps {
  query: PostListQuery;
  /** The posts to show, when the list has more in it than its page wants. */
  posts?: ThreadItem[];
  /** Names the list, so Back returns to the same place in it. */
  name: string;
  empty: ReactNode;
  /** Shown when the first page did not load. */
  failed?: ReactNode;
  /** Shown under the last post. */
  end?: ReactNode;
  /** Counts the posts that were on the screen as seen here. */
  seenIn?: ViewPlace;
  card?: Omit<PostCardProps, 'post' | 'first' | 'note'>;
  /** Why a post is in this list, above it. */
  note?: (post: ThreadItem) => string | undefined;
}

export function PostList({ query, posts: chosen, name, empty, failed, end, seenIn, card, note }: PostListProps) {
  const list = useRef<HTMLUListElement>(null);
  const edge = useRef<HTMLDivElement>(null);
  const online = useOnline();
  const { data, hasNextPage, fetchNextPage, isFetchingNextPage, isFetchNextPageError, dataUpdatedAt } = query;
  const pages = data?.pages.length ?? 0;

  // The server can rank a feed again in the middle of a visit, and then a post can come back.
  const posts = useMemo(() => {
    if (chosen) return chosen;
    const byId = new Map<number, ThreadItem>();
    data?.pages.forEach((page) => page.data.forEach((post) => byId.has(post.id) || byId.set(post.id, post)));
    return [...byId.values()];
  }, [data, chosen]);

  // Four screens before the end the next page starts to load. It asks again when a short page did not fill them.
  useEffect(() => {
    if (!edge.current || !hasNextPage || isFetchNextPageError) return;
    const observer = new IntersectionObserver(
      ([entry]) => entry.isIntersecting && void fetchNextPage({ cancelRefetch: false }),
      { root: edge.current.closest('.board-scroll'), rootMargin: '0px 0px 400% 0px' },
    );
    observer.observe(edge.current);
    return () => observer.disconnect();
  }, [pages, hasNextPage, isFetchNextPageError, fetchNextPage]);

  const isReady = posts.length > 0;
  useLayoutEffect(() => {
    const ul = list.current;
    if (!ul) return;
    const place = places.get(name);
    const scroller = ul.closest('.board-scroll') ?? window;
    let frame = 0;
    if (place && cameBack()) {
      // Posts get their real height when they come near the screen, so it takes a few frames to settle.
      const settle = (left: number) => {
        const slot = ul.querySelector(`[data-post-id="${place.post}"]`);
        if (!slot) return;
        scroller.scrollBy(0, slot.getBoundingClientRect().top - place.top);
        if (left > 0) frame = requestAnimationFrame(() => settle(left - 1));
      };
      settle(4);
    }
    const leave = watchPlace(() => {
      for (const slot of ul.children) {
        const { top, bottom } = slot.getBoundingClientRect();
        if (bottom <= 0) continue;
        places.set(name, { post: (slot as HTMLElement).dataset.postId!, top });
        return;
      }
    });
    return () => {
      cancelAnimationFrame(frame);
      leave();
    };
  }, [name, isReady]);

  if (!data) {
    if (!online) return <Empty title="You are offline" text="Posts load when the connection is back." />;
    if (query.isError) {
      return failed ?? (
        <Empty icon={<AlertTriangle size={26} />} title="Couldn't load posts">
          <button type="button" className="button is-solid" onClick={() => void query.refetch()}>
            Try again
          </button>
        </Empty>
      );
    }
    return <PostSkeletons />;
  }
  if (posts.length === 0 && !hasNextPage) return empty;

  return (
    <>
      {!online && (
        <p role="status" className="offline-note">
          You are offline. Showing posts from{' '}
          {new Date(dataUpdatedAt).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })}.
        </p>
      )}
      <ul ref={list} className="post-list">
        {posts.map((post, i) => (
          <Slot key={post.id} id={post.id} seenIn={seenIn}>
            <PostCard post={post} first={i < 2} note={note?.(post)} {...card} />
          </Slot>
        ))}
      </ul>
      <div ref={edge} />
      {isFetchingNextPage && <PostSkeleton />}
      {isFetchNextPageError && !isFetchingNextPage && (
        <p role="alert" className="list-note">
          Couldn&apos;t load more.{' '}
          <button type="button" className="link" onClick={() => void fetchNextPage()}>
            Try again
          </button>
        </p>
      )}
      {!hasNextPage && end && <div className="list-note">{end}</div>}
    </>
  );
}
