'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';

const PAGES = [
  ['/about/help', 'Help'],
  ['/about/story', 'Our story'],
  ['/about/news', 'News'],
  ['/about/privacy', 'Privacy'],
  ['/about/terms', 'Terms'],
];

export function TextNav() {
  const pathname = usePathname();
  return (
    <nav aria-label="Help and legal">
      {PAGES.map(([href, label]) => (
        <Link key={href} href={href} aria-current={pathname.startsWith(href) ? 'page' : undefined}>
          {label}
        </Link>
      ))}
    </nav>
  );
}
