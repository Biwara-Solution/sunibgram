'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { useEffect, useRef } from 'react';
import { useFeedLinks } from '@/hooks/useFeeds';
import { NewFeedButton } from './NewFeedButton';

/** The feeds above the posts, on screens where the left menu has no names. */
export function FeedLinks() {
  const pathname = usePathname();
  const nav = useRef<HTMLElement>(null);
  const links = [{ href: '/', label: 'For you' }, ...useFeedLinks()];
  const place = links.findIndex(({ href }) => href === pathname);

  // With many feeds the row is wider than the screen.
  useEffect(() => {
    const current = nav.current?.querySelector<HTMLElement>('[aria-current]');
    if (current) nav.current!.scrollLeft = current.offsetLeft - (nav.current!.offsetWidth - current.offsetWidth) / 2;
  }, [place]);

  return (
    <nav ref={nav} aria-label="Feeds" className="feed-links">
      {links.map(({ href, label }) => (
        <Link key={href} href={href} aria-current={pathname === href ? 'page' : undefined}>
          {label}
        </Link>
      ))}
      <NewFeedButton />
    </nav>
  );
}
