'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { NewFeedButton } from '@/components/feed/NewFeedButton';
import { Plus } from '@/components/ui/icons';
import { Logo } from '@/components/ui/Logo';
import { useFeedLinks } from '@/hooks/useFeeds';
import { useComposeStore } from '@/stores/composeStore';
import { MainMenu } from './MainMenu';
import { isCurrent, LIKED, MAIN_NAV, OWN_POSTS, SAVED } from './navItems';
import { NavLink } from './NavLink';

export function Sidebar() {
  const pathname = usePathname();
  const feeds = useFeedLinks();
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
      {[SAVED, LIKED].map((item) => (
        <NavLink key={item.href} item={item} size={21} className="side-item is-narrow" />
      ))}
      <div className="side-feeds">
        <h2>Your feeds</h2>
        <NewFeedButton />
      </div>
      {[...feeds, ...OWN_POSTS].map((feed) => (
        <Link
          key={feed.href}
          href={feed.href}
          aria-current={isCurrent(pathname, feed.href) ? 'page' : undefined}
          className="side-item is-feed side-label"
        >
          <span className="truncate">{feed.label}</span>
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
