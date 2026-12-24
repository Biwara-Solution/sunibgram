import { Suspense } from 'react';
import { Page } from '@/components/layout/Page';
import { BlockedAndMuted } from '@/components/settings/BlockedAndMuted';

export default function BlockedPage() {
  return (
    <Page title="Blocked and muted" back="/settings">
      <Suspense>
        <BlockedAndMuted />
      </Suspense>
    </Page>
  );
}
