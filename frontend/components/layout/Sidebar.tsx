'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { Plus } from '@/components/ui/icons';
import { Logo } from '@/components/ui/Logo';
import { useComposeStore } from '@/stores/composeStore';
import { MainMenu } from './MainMenu';
import { FEEDS, isCurrent, MAIN_NAV } from './navItems';
import { NavLink } from './NavLink';

export function Sidebar() {
  const pathname = usePathname();
  const openCompose = useComposeStore((s) => s.openCompose);

  return (
    <nav aria-label="Main" className="side">
      <div className="side-top">
        <Link href="/" aria-label="Sunibgram, home" className="side-logo">
          <Logo />
        </Link>
        <MainMenu />
      </div>
      {MAIN_NAV.map((item) => (
        <NavLink key={item.href} item={item} size={21} className="side-item" showLabel />
      ))}
      <h2 className="side-feeds">Your feeds</h2>
      {FEEDS.map((feed) => (
        <Link
          key={feed.href}
          href={feed.href}
          aria-current={isCurrent(pathname, feed.href) ? 'page' : undefined}
          className="side-item is-feed side-label"
        >
          {feed.label}
        </Link>
      ))}
      <button
        type="button"
        className="button is-solid"
        aria-label="New post"
        onClick={openCompose}
        style={{ flex: 'none', marginTop: 'auto' }}
      >
        <Plus size={20} />
        <span className="side-label">New post</span>
      </button>
    </nav>
  );
}
