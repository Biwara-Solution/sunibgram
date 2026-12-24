'use client';

import { useInfiniteQuery } from '@tanstack/react-query';
import { useEffect, useRef, useState } from 'react';
import { Search } from '@/components/ui/icons';
import { loadGifs, mediaUrl } from '@/lib/services/gifs';

export { hasGifs } from '@/lib/services/gifs';

interface GifPickerProps {
  onSelect: (gifUrl: string) => void;
}

export function GifPicker({ onSelect }: GifPickerProps) {
  const [typed, setTyped] = useState('');
  const [query, setQuery] = useState('');
  const edge = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const wait = setTimeout(() => setQuery(typed.trim()), 350);
    return () => clearTimeout(wait);
  }, [typed]);

  const { data, isPending, isError, isFetching, hasNextPage, fetchNextPage, refetch } = useInfiniteQuery({
    queryKey: ['klipy', query],
    queryFn: ({ pageParam }) => loadGifs(query, pageParam),
    initialPageParam: 1,
    getNextPageParam: (last) => (last.data?.has_next ? (last.data.current_page ?? 0) + 1 : undefined),
    refetchOnWindowFocus: false,
    retry: false,
    // Switching between Emoji and GIF mounts this again, and every student shares one KLIPY key.
    staleTime: 10 * 60_000,
  });

  const pages = data?.pages.length ?? 0;
  useEffect(() => {
    if (!edge.current || !hasNextPage || isError) return;
    const observer = new IntersectionObserver(
      ([entry]) => entry.isIntersecting && void fetchNextPage({ cancelRefetch: false }),
      { rootMargin: '300px' },
    );
    observer.observe(edge.current);
    return () => observer.disconnect();
  }, [pages, hasNextPage, isError, fetchNextPage]);

  const gifs = (data?.pages ?? []).flatMap((page) =>
    (page.data?.data ?? []).flatMap((gif) => {
      const url = mediaUrl(gif);
      return url ? [{ url, title: gif.title || 'GIF', key: gif.slug ?? url }] : [];
    }),
  );

  return (
    <div className="gif-picker">
      <label className="search-field">
        <Search size={18} />
        <input
          value={typed}
          aria-label="Search GIFs"
          placeholder="Search GIFs"
          onChange={(e) => setTyped(e.target.value)}
          // Enter would send the post that this sits in.
          onKeyDown={(e) => e.key === 'Enter' && e.preventDefault()}
        />
      </label>
      <div className="gif-list">
        <ul>
          {gifs.map(({ url, title, key }, i) => (
            <li key={`${key}-${i}`}>
              <button type="button" aria-label={`Add ${title}`} onClick={() => onSelect(url)}>
                {/* eslint-disable-next-line @next/next/no-img-element */}
                <img src={url} alt="" loading="lazy" width={160} height={120} />
              </button>
            </li>
          ))}
        </ul>
        {isError ? (
          <p role="alert">
            Couldn&apos;t load GIFs.{' '}
            <button type="button" className="link" onClick={() => void refetch()}>
              Try again
            </button>
          </p>
        ) : isPending || isFetching ? (
          <p role="status">Loading GIFs</p>
        ) : (
          gifs.length === 0 && <p>No GIFs found</p>
        )}
        <div ref={edge} />
      </div>
      <p className="gif-source">GIFs from KLIPY</p>
    </div>
  );
}
