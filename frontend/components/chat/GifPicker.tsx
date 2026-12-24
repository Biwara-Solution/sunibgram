'use client';

import { useInfiniteQuery } from '@tanstack/react-query';
import { useEffect, useRef, useState } from 'react';
import { Search } from '@/components/ui/icons';

const API_KEY = process.env.NEXT_PUBLIC_KLIPY_API_KEY ?? '';
const BASE = 'https://api.klipy.com/api/v1';
const MEDIA_URL = /^https?:\/\/[^\s"']+\.(gif|webp|mp4)(\?[^\s"']*)?(#[^\s"']*)?$/i;

export const hasGifs = API_KEY.length > 0;

interface Gif {
  slug?: string;
  title?: string;
  [key: string]: unknown;
}

interface GifPage {
  result: boolean;
  data?: { data?: Gif[]; current_page?: number; has_next?: boolean };
}

/** Klipy puts the picture under a different name per size, so this takes the first address that is one. */
function mediaUrl(node: unknown, depth = 0): string | undefined {
  if (typeof node === 'string') return MEDIA_URL.test(node) ? node : undefined;
  if (depth > 6 || typeof node !== 'object' || node === null) return undefined;
  for (const value of Object.values(node)) {
    const found = mediaUrl(value, depth + 1);
    if (found) return found;
  }
}

async function loadGifs(query: string, page: number): Promise<GifPage> {
  const params = new URLSearchParams({ per_page: '24', page: String(page) });
  if (query) params.set('q', query);
  const res = await fetch(`${BASE}/${API_KEY}/gifs/${query ? 'search' : 'trending'}?${params}`);
  const body = (await res.json().catch(() => null)) as GifPage | null;
  // Klipy answers 200 with result false when the key is wrong or used too often.
  if (!res.ok || !body?.result) throw new Error('GIFs did not load');
  return body;
}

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
