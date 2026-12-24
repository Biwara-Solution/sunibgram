'use client';

import { toast } from 'sonner';
import { Page } from '@/components/layout/Page';
import { Loaded } from '@/components/settings/Loaded';
import { useUpdateUserTheme, useUserSettings } from '@/hooks/useUserSettings';
import { errorText } from '@/lib/errorText';
import type { UserTheme } from '@/lib/services/userSettings';

const THEMES: { value: UserTheme; label: string; text?: string }[] = [
  { value: 'system', label: 'Same as your device', text: 'Changes when your phone or laptop does' },
  { value: 'white', label: 'Light' },
  { value: 'black', label: 'Dark' },
];

export default function ThemePage() {
  const settings = useUserSettings();
  const { mutate } = useUpdateUserTheme();
  const choose = (user_theme: UserTheme) =>
    mutate(
      { user_theme },
      {
        onError: (error) =>
          toast.error(errorText(error, 'Not saved.'), {
            action: { label: 'Save again', onClick: () => choose(user_theme) },
          }),
      },
    );

  return (
    <Page title="Theme" back="/settings">
      <Loaded query={settings}>
        {({ user_theme }) => (
          <fieldset className="choices">
            <legend className="sr-only">Theme</legend>
            {THEMES.map(({ value, label, text }) => (
              <label key={value} className="choice setting-row">
                <span>
                  <b>{label}</b>
                  {text}
                </span>
                <input type="radio" name="theme" checked={user_theme === value} onChange={() => choose(value)} />
              </label>
            ))}
          </fieldset>
        )}
      </Loaded>
    </Page>
  );
}
