'use client';

import { useEffect, useRef } from 'react';
import { photoSizes } from '@/lib/photo';
import type { ThreadMediaResponse } from '@/lib/services/threads';

const TALLEST = 430;
export const isVideo = (url: string) => /\.(mp4|webm|mov|m4v)($|\?)/i.test(url);

/** Plays without sound while most of it is in view. */
function FeedVideo({ url }: { url: string }) {
  const ref = useRef<HTMLVideoElement>(null);

  useEffect(() => {
    const video = ref.current;
    if (!video || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const observer = new IntersectionObserver(
      ([entry]) => {
        if (!entry.isIntersecting) return video.pause();
        // One at a time: the last one that came into view plays.
        document.querySelectorAll<HTMLVideoElement>('video[data-feed]').forEach((other) => other !== video && other.pause());
        video.play().catch(() => {});
      },
      { threshold: 0.6 },
    );
    observer.observe(video);
    return () => observer.disconnect();
  }, []);

  return <video ref={ref} data-feed src={url} muted loop playsInline controls preload="metadata" />;
}

interface PostMediaProps {
  media: ThreadMediaResponse[];
  author: string;
  /** Loads at once, because it is on the first screen. */
  first?: boolean;
  onOpen?: (index: number) => void;
}

/** One photo keeps its shape. The space is there before the file, so nothing jumps. */
export function PostMedia({ media, author, first, onOpen }: PostMediaProps) {
  if (media.length === 0) return null;
  const only = media.length === 1 ? media[0] : undefined;
  const shape = only?.width && only.height ? only.width / only.height : 4 / 3;
  // The text column is 530 px wide. Several photos lie two next to each other.
  const sizes = (i: number) => {
    if (only) return `(max-width: 639px) 85vw, ${Math.min(530, only.width || Infinity, Math.round(TALLEST * shape))}px`;
    return media.length === 3 && i === 0 ? '(max-width: 639px) 85vw, 530px' : '(max-width: 639px) 43vw, 265px';
  };

  return (
    <div
      className="post-media"
      data-count={Math.min(media.length, 4)}
      style={only && { aspectRatio: shape, maxWidth: Math.min(only.width || Infinity, TALLEST * shape) }}
    >
      {media.map((item, i) =>
        isVideo(item.url) ? (
          <FeedVideo key={item.media_id} url={item.url} />
        ) : (
          <button
            key={item.media_id}
            type="button"
            disabled={!onOpen}
            aria-label={`Open photo ${media.length > 1 ? `${i + 1} of ${media.length} ` : ''}by ${author}`}
            onClick={() => onOpen?.(i)}
          >
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img
              src={item.url}
              srcSet={photoSizes(item.url, item.width)}
              sizes={sizes(i)}
              alt=""
              width={item.width || undefined}
              height={item.height || undefined}
              loading={first ? 'eager' : 'lazy'}
              fetchPriority={first && i === 0 ? 'high' : undefined}
              decoding="async"
            />
          </button>
        ),
      )}
    </div>
  );
}
