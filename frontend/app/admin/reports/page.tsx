'use client';

import { useState } from 'react';
import { List } from '@/components/admin/List';
import { exactTime, Head, Label, REPORT_STATUS, statusTexts } from '@/components/admin/parts';
import { ReportSheet } from '@/components/admin/ReportSheet';
import { useAdminList } from '@/hooks/useAdmin';
import { getReports, type Report } from '@/lib/services/admin';
import { timeAgo } from '@/lib/utils';

const KIND = { person: 'Account', post: 'Post', reply: 'Reply' };

function nameOf({ about, person }: Report) {
  const who = person?.username ?? 'a deleted account';
  return about === 'person' ? `${KIND.person} ${who}` : `${KIND[about]} by ${who}`;
}

export default function AdminReportsPage() {
  const list = useAdminList('reports', getReports);
  const [open, setOpen] = useState<Report>();
  const next = list.query.data?.data.find((r) => r.status === 'pending' && r.id !== open?.id);

  return (
    <>
      <Head title="Reports" />
      <List
        list={list}
        name={['report', 'reports']}
        search="Search reports"
        filter={{ label: 'Status', options: statusTexts(REPORT_STATUS) }}
        rowKey={(r) => r.id}
        empty="New ones show here, oldest first."
        columns={[
          {
            title: 'What was reported',
            width: 36,
            cell: (r) => (
              <>
                <button type="button" className="adm-open" onClick={() => setOpen(r)}>
                  {nameOf(r)}
                </button>
                <span className="adm-line">{r.text || (r.has_media ? 'Only photos' : r.explanation)}</span>
                <small className="is-phone">
                  {r.type}, by {r.reporter.username || 'a deleted account'}
                </small>
              </>
            ),
          },
          { title: 'Type', width: 15, wide: true, cell: (r) => r.type },
          { title: 'Reported by', width: 18, wide: true, cell: (r) => r.reporter.username || 'Deleted account' },
          { title: 'When', width: 13, wide: true, cell: (r) => <time title={exactTime(r.created_at)}>{timeAgo(r.created_at)}</time> },
          { title: 'Status', width: 18, cell: (r) => <Label {...REPORT_STATUS[r.status]} /> },
        ]}
      />
      {open && (
        <ReportSheet key={open.id} report={open} onNext={next && (() => setOpen(next))} onClose={() => setOpen(undefined)} />
      )}
    </>
  );
}
