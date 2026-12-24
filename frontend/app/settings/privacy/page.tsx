'use client';

import { useState } from 'react';
import { Page } from '@/components/layout/Page';
import { Loaded } from '@/components/settings/Loaded';
import { Ask } from '@/components/ui/Modal';
import { Switch } from '@/components/ui/Switch';
import { useUpdateUserSettings, useUserSettings } from '@/hooks/useUserSettings';
import { errorText } from '@/lib/errorText';

export default function PrivacyPage() {
  const settings = useUserSettings();
  const save = useUpdateUserSettings();
  const [asking, setAsking] = useState<'private' | 'public'>();

  return (
    <Page title="Privacy" tabTitle="Your privacy" back="/settings">
      <Loaded query={settings}>
        {({ is_private }) => (
          <div className="setting-row">
            <span>
              <b>Private account</b>
              Only followers you accept see your posts. People who follow you now stay.
            </span>
            <Switch
              label="Private account"
              checked={is_private}
              onChange={(on) => {
                save.reset();
                setAsking(on ? 'private' : 'public');
              }}
            />
          </div>
        )}
      </Loaded>
      {asking && (
        <Ask
          title={`Make your account ${asking}?`}
          text={
            asking === 'private'
              ? 'New followers need your OK. Your posts leave For you and Search for everyone else.'
              : 'Every student can see your posts, the older ones too. People who asked to follow you become followers.'
          }
          ok={`Make ${asking}`}
          busy={save.isPending}
          error={save.isError ? errorText(save.error, 'Not saved. Try again.') : undefined}
          onOk={() => save.mutate({ is_private: asking === 'private' }, { onSuccess: () => setAsking(undefined) })}
          onClose={() => setAsking(undefined)}
        />
      )}
    </Page>
  );
}
