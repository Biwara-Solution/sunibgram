'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import { ArrowLeft, Check, ChevronRight, Menu as MenuIcon } from '@/components/ui/icons';
import { LogoutAsk } from '@/components/settings/LogoutAsk';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { useUpdateUserTheme, useUserSettings } from '@/hooks/useUserSettings';
import type { UserTheme } from '@/lib/services/userSettings';
import { useAuthStore } from '@/stores/authStore';

const THEMES: { value: UserTheme; label: string }[] = [
  { value: 'white', label: 'Light' },
  { value: 'black', label: 'Dark' },
  { value: 'system', label: 'Same as device' },
];

/** The menu beside the logo. */
export function MainMenu() {
  const router = useRouter();
  const isAdmin = useAuthStore((s) => s.user?.roleName === 'admin');
  const theme = useUserSettings().data?.user_theme;
  const updateTheme = useUpdateUserTheme();
  const [appearance, setAppearance] = useState(false);
  const [leaving, setLeaving] = useState(false);

  return (
    <>
      <Menu
        label={appearance ? 'Appearance' : 'Menu'}
        align="start"
        width={240}
        onClose={() => setAppearance(false)}
        trigger={(props) => (
          <button {...props} className="icon-button" aria-label="Menu" style={{ color: 'var(--sec)' }}>
            <MenuIcon size={21} />
          </button>
        )}
      >
        {appearance ? (
          <>
            <button
              type="button"
              role="menuitem"
              className="menu-item"
              style={{ justifyContent: 'flex-start', fontWeight: 600 }}
              onClick={() => setAppearance(false)}
            >
              <ArrowLeft size={20} />
              Appearance
            </button>
            <hr />
            {THEMES.map((t) => (
              <MenuItem
                key={t.value}
                keepOpen
                checked={theme === t.value}
                icon={theme === t.value && <Check size={19} />}
                onSelect={() => updateTheme.mutate({ user_theme: t.value })}
              >
                {t.label}
              </MenuItem>
            ))}
          </>
        ) : (
          <>
            <MenuItem keepOpen icon={<ChevronRight size={18} />} onSelect={() => setAppearance(true)}>
              Appearance
            </MenuItem>
            <MenuItem onSelect={() => router.push('/settings')}>Settings</MenuItem>
            {isAdmin && <MenuItem onSelect={() => router.push('/admin')}>Admin</MenuItem>}
            <hr />
            <MenuItem onSelect={() => router.push('/settings/feedback')}>Send feedback</MenuItem>
            <MenuItem danger onSelect={() => setLeaving(true)}>
              Log out
            </MenuItem>
          </>
        )}
      </Menu>
      {leaving && <LogoutAsk onClose={() => setLeaving(false)} />}
    </>
  );
}
