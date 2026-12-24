'use client';

import { List } from '@/components/admin/List';
import { Head } from '@/components/admin/parts';
import { useAdminNames } from '@/hooks/useAdmin';
import { getTrendReasons } from '@/lib/services/admin';

/** Hidden for now, see the redirect in next.config.ts. */
export default function AdminTrendingReportsPage() {
  return (
    <>
      <Head title="Trending reports" text="Why students reported a trending topic." />
      <List
        list={useAdminNames('trend-reasons', getTrendReasons, (r) => r.label)}
        name={['reason', 'reasons']}
        search="Search reasons"
        rowKey={(r) => r.code}
        empty="Reported topics show here."
        columns={[
          { title: 'Reason', width: 70, cell: (r) => <b>{r.label}</b> },
          { title: 'Reports', width: 30, cell: (r) => r.count.toLocaleString('en') },
        ]}
      />
    </>
  );
}
