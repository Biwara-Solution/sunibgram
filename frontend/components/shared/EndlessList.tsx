'use client';

import type { ReactNode } from 'react';
import { AlertTriangle } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useInfiniteScroll } from '@/hooks/useInfiniteScroll';
import type { usePostList } from '@/hooks/usePostList';
import type { FoundPage } from '@/lib/services/explore';
import { PeopleLoading } from './PersonRow';

interface EndlessListProps<T> {
  query: ReturnType<typeof usePostList<FoundPage<T>>>;
  id: (item: T) => string | number;
  row: (item: T) => ReactNode;
  empty: ReactNode;
  /** Shown when the first page did not load. */
  failed?: ReactNode;
  className?: string;
}

/** People, communities or events that load page by page. Posts have their own list. */
export function EndlessList<T>({ query, id, row, empty, failed, className }: EndlessListProps<T>) {
  const { data, isError, refetch, hasNextPage, isFetchingNextPage, isFetchNextPageError, fetchNextPage } = query;
  const edge = useInfiniteScroll({
    enabled: !isFetchNextPageError,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: () => void fetchNextPage(),
  });
  if (!data) {
    if (!isError) return <PeopleLoading />;
    return (
      failed ?? (
        <Empty icon={<AlertTriangle size={26} />} title="Couldn't load this list">
          <button type="button" className="button is-solid" onClick={() => void refetch()}>
            Try again
          </button>
        </Empty>
      )
    );
  }

  // Something that moved up while the next page loaded is in both pages.
  const items = new Map(data.pages.flatMap((page) => page.data).map((item) => [id(item), item]));
  if (items.size === 0) return empty;
  return (
    <>
      <ul className={className}>
        {[...items].map(([key, item]) => (
          <li key={key}>{row(item)}</li>
        ))}
      </ul>
      <div ref={edge} />
      {isFetchNextPageError && !isFetchingNextPage && (
        <p role="alert" className="list-note">
          Couldn&apos;t load more.{' '}
          <button type="button" className="link" onClick={() => void fetchNextPage()}>
            Try again
          </button>
        </p>
      )}
    </>
  );
}
