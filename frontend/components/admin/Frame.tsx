'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { useEffect, useState, type ReactNode } from 'react';
import { Avatar } from '@/components/shared/Avatar';
import { Empty } from '@/components/ui/Empty';
import { Logo } from '@/components/ui/Logo';
import { DialogShell } from '@/components/ui/Modal';
import {
  AlertTriangle, ArrowLeft, CalendarDays, Database, Flag, GraduationCap, LayoutDashboard, Menu, MessageSquare, Moon,
  PanelClose, PanelOpen, Search, Shield, Sun, Tags, User, X,
} from '@/components/ui/icons';
import { useMediaQuery } from '@/hooks/useMediaQuery';
import { useMyProfile } from '@/hooks/useMyProfile';
import { useUpdateUserTheme, useUserSettings } from '@/hooks/useUserSettings';
import { useAuthStore } from '@/stores/authStore';
import { SearchWindow } from './SearchWindow';

const GROUPS = [
  [{ href: '/admin', label: 'Overview', icon: LayoutDashboard }],
  [
    { href: '/admin/users', label: 'Users', icon: User },
    { href: '/admin/roles', label: 'Roles', icon: Shield },
    { href: '/admin/feedback', label: 'Feedback', icon: MessageSquare },
  ],
  [
    { href: '/admin/reports', label: 'Reports', icon: Flag },
    { href: '/admin/report-types', label: 'Report types', icon: AlertTriangle },
  ],
  [
    { href: '/admin/events', label: 'Events', icon: CalendarDays },
    { href: '/admin/faculties', label: 'Faculties', icon: GraduationCap },
    { href: '/admin/categories', label: 'Categories', icon: Tags },
  ],
  [{ href: '/admin/database', label: 'Database', icon: Database }],
];

const COLLAPSED_KEY = 'sunibgram-admin-menu';

function wasCollapsed() {
  try {
    return localStorage.getItem(COLLAPSED_KEY) === 'collapsed';
  } catch {
    return false;
  }
}

function Links({ onOpen, titles }: { onOpen?: () => void; titles?: boolean }) {
  const pathname = usePathname();
  return (
    <nav aria-label="Admin">
      {GROUPS.map((links) => (
        <ul key={links[0].href}>
          {links.map(({ href, label, icon: Icon }) => (
            <li key={href}>
              <Link
                href={href}
                className="adm-link"
                title={titles ? label : undefined}
                aria-current={pathname === href || (href !== '/admin' && pathname.startsWith(`${href}/`)) ? 'page' : undefined}
                onClick={onOpen}
              >
                <Icon size={17} />
                <span>{label}</span>
              </Link>
            </li>
          ))}
        </ul>
      ))}
    </nav>
  );
}

function BackLink({ title }: { title?: string }) {
  return (
    <Link href="/" className="adm-link" title={title}>
      <ArrowLeft size={17} />
      <span>Back to Sunibgram</span>
    </Link>
  );
}

function ThemeButton() {
  const theme = useUserSettings().data?.user_theme;
  const deviceIsDark = useMediaQuery('(prefers-color-scheme: dark)');
  const update = useUpdateUserTheme();
  const isDark = theme === 'black' || (theme !== 'white' && deviceIsDark);
  return (
    <button
      type="button"
      className="icon-button"
      aria-label={isDark ? 'Use the light theme' : 'Use the dark theme'}
      onClick={() => update.mutate({ user_theme: isDark ? 'white' : 'black' })}
    >
      {isDark ? <Sun size={18} /> : <Moon size={18} />}
    </button>
  );
}

function Name() {
  return (
    <span className="adm-name">
      Sunibgram<span>Admin</span>
    </span>
  );
}

/** The admin has its own bar, menu and colours. Students never load it. */
export function Frame({ children }: { children: ReactNode }) {
  const isAdmin = useAuthStore((s) => s.user?.roleName === 'admin');
  const { data: me } = useMyProfile();
  const [collapsed, setCollapsed] = useState(wasCollapsed);
  const [open, setOpen] = useState<'menu' | 'search'>();
  const close = () => setOpen(undefined);

  useEffect(() => {
    if (!isAdmin) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key.toLowerCase() !== 'k' || !(e.ctrlKey || e.metaKey) || document.querySelector('dialog[open]')) return;
      e.preventDefault();
      setOpen('search');
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [isAdmin]);

  if (!isAdmin) {
    return (
      <main id="main" style={{ paddingTop: '18vh' }}>
        <title>Admins only, Sunibgram</title>
        <Empty title="Admins only" text="Your account cannot open this page.">
          <Link href="/" className="button">
            Back to Sunibgram
          </Link>
        </Empty>
      </main>
    );
  }

  const collapse = () => {
    setCollapsed(!collapsed);
    try {
      localStorage.setItem(COLLAPSED_KEY, collapsed ? 'open' : 'collapsed');
    } catch {
      // Private windows can refuse storage. The menu still works for this visit.
    }
  };
  const account = (
    <Link href="/profile" className="icon-button" aria-label={`Your account${me ? `, ${me.username}` : ''}`}>
      <Avatar username={me?.username ?? ''} avatarUrl={me?.avatar} size={32} />
    </Link>
  );

  return (
    <div className="adm" data-collapsed={collapsed || undefined}>
      <a href="#main" className="skip-link">
        Skip to content
      </a>
      <div className="adm-top">
        <header className="adm-bar">
          <Link href="/admin" className="adm-home">
            <Logo size={24} />
            <Name />
          </Link>
          <button type="button" className="adm-search" aria-keyshortcuts="Control+K" onClick={() => setOpen('search')}>
            <Search size={16} />
            <span>Search users, reports, events</span>
            <kbd>Ctrl K</kbd>
          </button>
          <div className="adm-bar-end">
            <ThemeButton />
            {account}
          </div>
        </header>
      </div>
      <header className="adm-phone-bar">
        <button type="button" className="icon-button" aria-label="Open the menu" onClick={() => setOpen('menu')}>
          <Menu size={20} />
        </button>
        <Logo size={22} />
        <Name />
        <button type="button" className="icon-button" aria-label="Search" onClick={() => setOpen('search')}>
          <Search size={20} />
        </button>
        {account}
      </header>
      <div className="adm-body">
        <aside className="adm-side">
          <Links titles={collapsed} />
          <div className="adm-side-foot">
            <BackLink title={collapsed ? 'Back to Sunibgram' : undefined} />
            <button
              type="button"
              className="icon-button"
              aria-label={collapsed ? 'Expand the menu' : 'Collapse the menu'}
              aria-expanded={!collapsed}
              onClick={collapse}
            >
              {collapsed ? <PanelOpen size={17} /> : <PanelClose size={17} />}
            </button>
          </div>
        </aside>
        <main id="main" className="adm-main">
          {children}
        </main>
      </div>
      {open === 'menu' && (
        <DialogShell label="Menu" className="adm-drawer" onClose={close}>
          <header>
            <h2>Menu</h2>
            <button type="button" className="icon-button" aria-label="Close the menu" onClick={close}>
              <X size={20} />
            </button>
          </header>
          <Links onOpen={close} />
          <footer>
            <BackLink />
            <ThemeButton />
          </footer>
        </DialogShell>
      )}
      {open === 'search' && <SearchWindow onClose={close} />}
    </div>
  );
}
