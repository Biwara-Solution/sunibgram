'use client';

import type { ReactNode } from 'react';
import { useInfiniteScroll } from '@/hooks/useInfiniteScroll';
import type { useProfileMedia } from '@/hooks/useProfilePosts';
import { MediaGrid } from './MediaGrid';

/** The photos and videos of a profile or a community, page by page. */
export function MediaList({ query, empty }: { query: ReturnType<typeof useProfileMedia>; empty: ReactNode }) {
  const { data, isError, refetch, hasNextPage, isFetchingNextPage, fetchNextPage } = query;
  const edge = useInfiniteScroll({
    enabled: !!data && !isError,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: () => void fetchNextPage(),
  });
  const items = data?.pages.flatMap((page) => page.data).filter(({ media }) => media.length > 0) ?? [];

  if (!data && !isError) {
    return (
      <div role="status" aria-label="Loading photos" className="media-grid">
        {Array.from({ length: 9 }, (_, i) => (
          <span key={i} className="bone" style={{ aspectRatio: 1, borderRadius: 0 }} />
        ))}
      </div>
    );
  }
  return (
    <>
      {data && items.length === 0 && !hasNextPage && empty}
      <MediaGrid threads={items.map(({ thread_id, media }) => ({ id: thread_id, media }))} />
      <div ref={edge} />
      {isError && (
        <p role="alert" className="list-note">
          Couldn&apos;t load {data ? 'more' : 'the photos'}.{' '}
          <button type="button" className="link" onClick={() => void (data ? fetchNextPage() : refetch())}>
            Try again
          </button>
        </p>
      )}
    </>
  );
}
