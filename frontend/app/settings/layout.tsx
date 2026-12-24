'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { useState, type ReactNode } from 'react';
import { TwoPane } from '@/components/layout/Page';
import { LogoutAsk } from '@/components/settings/LogoutAsk';
import { Archive, Ban, ChevronRight, Eye, Lock, Moon, Shield, SquarePen, User } from '@/components/ui/icons';

const GROUPS = [
  {
    title: 'Your account',
    links: [
      { href: '/settings/account', label: 'Account', icon: User },
      { href: '/settings/password', label: 'Password', icon: Lock },
      { href: '/settings/archive', label: 'Archive', icon: Archive },
    ],
  },
  {
    title: 'Who can see and reach you',
    links: [
      { href: '/settings/privacy', label: 'Privacy', icon: Shield },
      { href: '/settings/blocked', label: 'Blocked and muted', icon: Ban },
    ],
  },
  {
    title: 'The app',
    links: [
      { href: '/settings/theme', label: 'Theme', icon: Moon },
      { href: '/about/algorithm', label: 'How the feed works', icon: Eye },
      { href: '/settings/feedback', label: 'Send feedback', icon: SquarePen },
    ],
  },
];

export default function SettingsLayout({ children }: { children: ReactNode }) {
  const pathname = usePathname();
  const [leaving, setLeaving] = useState(false);
  const open = pathname === '/settings' ? '/settings/account' : pathname;

  return (
    <TwoPane
      show={pathname === '/settings' ? 'list' : 'page'}
      title="Settings"
      list={
        <nav aria-label="Settings" className="settings-list">
          {GROUPS.map(({ title, links }) => (
            <section key={title}>
              <h3>{title}</h3>
              {links.map(({ href, label, icon: Icon }) => (
                <Link key={href} href={href} aria-current={open === href ? 'page' : undefined}>
                  <Icon size={20} />
                  <span>{label}</span>
                  <ChevronRight size={16} />
                </Link>
              ))}
            </section>
          ))}
          <button type="button" className="button" onClick={() => setLeaving(true)}>
            Log out
          </button>
          {leaving && <LogoutAsk onClose={() => setLeaving(false)} />}
        </nav>
      }
    >
      {children}
    </TwoPane>
  );
}
