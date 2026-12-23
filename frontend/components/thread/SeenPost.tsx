'use client';

import { useEffect, useRef, type ReactNode } from 'react';
import { watchPost } from '@/lib/seenPosts';

/** Wraps a post in the home feeds, so the feed knows it was on screen. */
export function SeenPost({ id, children }: { id: number; children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => (ref.current ? watchPost(ref.current) : undefined), [id]);
  return (
    <div ref={ref} data-post-id={id}>
      {children}
    </div>
  );
}
