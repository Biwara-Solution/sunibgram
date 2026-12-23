'use client';

import { useEffect } from 'react';
import { THEME_STORAGE_KEY, useUserSettings } from '@/hooks/useUserSettings';
import { useMediaQuery } from '@/hooks/useMediaQuery';

/** Puts the chosen theme on the page. "system" follows the device, also when the device changes. */
export function ThemeSync() {
  const theme = useUserSettings().data?.user_theme;
  const deviceIsDark = useMediaQuery('(prefers-color-scheme: dark)');

  useEffect(() => {
    let choice = theme;
    try {
      // The script in app/layout.tsx reads this before the first paint of the next visit.
      if (theme) localStorage.setItem(THEME_STORAGE_KEY, theme);
      choice ??= (localStorage.getItem(THEME_STORAGE_KEY) as typeof theme) ?? undefined;
    } catch {
      // Private windows can refuse storage. The theme still works for this visit.
    }
    document.documentElement.dataset.theme =
      choice === 'black' || choice === 'white' ? choice : deviceIsDark ? 'black' : 'white';
  }, [theme, deviceIsDark]);

  return null;
}
