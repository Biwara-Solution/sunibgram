'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';

const LINKS = [
  { href: '/', label: 'For you' },
  { href: '/following', label: 'Following' },
  { href: '/faculty', label: 'My faculty' },
];

/** The three feeds above the posts, on screens where the left menu has no names. */
export function FeedLinks() {
  const pathname = usePathname();
  return (
    <nav aria-label="Feeds" className="feed-links">
      {LINKS.map(({ href, label }) => (
        <Link key={href} href={href} aria-current={pathname === href ? 'page' : undefined}>
          {label}
        </Link>
      ))}
    </nav>
  );
}
