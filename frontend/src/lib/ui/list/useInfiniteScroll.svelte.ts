import type { Attachment } from 'svelte/attachments';

interface UseInfiniteScrollOptions {
  enabled?: boolean;
  hasNextPage: boolean;
  isFetchingNextPage: boolean;
  /** A page that failed waits for "Try again". */
  isFetchNextPageError: boolean;
  onLoadMore: () => void;
  /** The box that scrolls, when it is not the page. */
  root?: HTMLElement | null;
}

/** Attach it to an empty element at the end of the list. */
export function useInfiniteScroll(options: () => UseInfiniteScrollOptions): Attachment<HTMLElement> {
  return (target) => {
    const { enabled = true, hasNextPage, isFetchingNextPage, isFetchNextPageError, onLoadMore, root } = options();
    if (!enabled || !hasNextPage || isFetchingNextPage || isFetchNextPageError) return;
    const observer = new IntersectionObserver(([entry]) => entry.isIntersecting && onLoadMore(), {
      root: root ?? target.closest('.board-scroll'),
      rootMargin: '240px 0px',
    });
    observer.observe(target);
    return () => observer.disconnect();
  };
}
