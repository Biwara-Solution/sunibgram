'use client';

import Link from 'next/link';
import { useRef } from 'react';
import { Menu, Settings, Shield, X } from '@/components/ui/icons';
import { Avatar } from '@/components/shared/Avatar';
import { FacultyTag } from '@/components/shared/FacultyTag';
import { Switch } from '@/components/ui/Switch';
import { useMyProfile } from '@/hooks/useMyProfile';
import { useUpdateUserTheme, useUserSettings } from '@/hooks/useUserSettings';
import { useMediaQuery } from '@/hooks/useMediaQuery';
import { useAuthStore } from '@/stores/authStore';
import { COMMUNITIES, EVENTS, LIKED, SAVED } from './navItems';

/** What does not fit in the bottom bar. */
export function PhoneMenu() {
  const drawer = useRef<HTMLDialogElement>(null);
  const { data: me } = useMyProfile();
  const isAdmin = useAuthStore((s) => s.user?.roleName === 'admin');
  const theme = useUserSettings().data?.user_theme;
  const deviceIsDark = useMediaQuery('(prefers-color-scheme: dark)');
  const updateTheme = useUpdateUserTheme();
  const close = () => drawer.current?.close();

  const links = [
    COMMUNITIES,
    EVENTS,
    SAVED,
    LIKED,
    { href: '/settings', label: 'Settings', icon: Settings },
    ...(isAdmin ? [{ href: '/admin', label: 'Admin', icon: Shield }] : []),
  ];

  return (
    <>
      <button type="button" className="icon-button" aria-label="Open menu" onClick={() => drawer.current?.showModal()}>
        <Menu size={22} />
      </button>
      <dialog
        ref={drawer}
        aria-label="Menu"
        className="drawer"
        onClick={(e) => {
          if (e.target === e.currentTarget) close();
        }}
      >
        <div className="drawer-body">
          <div style={{ display: 'flex', alignItems: 'center', gap: 12, padding: '6px 10px 18px' }}>
            <Avatar username={me?.username ?? ''} avatarUrl={me?.avatar} size={46} />
            <div style={{ flex: 1, minWidth: 0 }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: 7, fontSize: 16, fontWeight: 600 }}>
                <span className="truncate">{me?.username}</span>
                <FacultyTag name={me?.faculty?.faculty_name} />
              </div>
              <Link href="/profile" onClick={close} className="link" style={{ color: 'var(--link)', fontSize: 14 }}>
                See your profile
              </Link>
            </div>
            <button type="button" className="icon-button" aria-label="Close menu" onClick={close}>
              <X size={22} />
            </button>
          </div>
          <nav aria-label="More">
            {links.map(({ href, label, icon: Icon }) => (
              <Link key={href} href={href} onClick={close} className="drawer-item">
                <Icon size={23} />
                {label}
              </Link>
            ))}
          </nav>
          <div className="drawer-theme">
            <span>
              <span style={{ display: 'block', fontWeight: 500 }}>Dark theme</span>
              <span style={{ display: 'block', color: 'var(--ter)', fontSize: 13.5, lineHeight: '19px' }}>
                {theme === 'system' ? 'Follows your device until you change it' : 'You chose this yourself'}
              </span>
            </span>
            <Switch
              label="Dark theme"
              checked={theme === 'black' || (theme === 'system' && deviceIsDark)}
              onChange={(dark) => updateTheme.mutate({ user_theme: dark ? 'black' : 'white' })}
            />
          </div>
          {/* The message of the hook lies behind this drawer. */}
          {updateTheme.isError && (
            <p role="alert" className="error-text" style={{ padding: '0 10px' }}>
              Couldn&apos;t save the theme. Try again.
            </p>
          )}
        </div>
      </dialog>
    </>
  );
}
