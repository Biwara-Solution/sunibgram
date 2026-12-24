'use client';

import { InsightsView } from '@/components/insights/InsightsView';
import { Page } from '@/components/layout/Page';

export default function InsightsPage() {
  return (
    <Page title="Insights" back="/profile">
      <InsightsView />
    </Page>
  );
}
