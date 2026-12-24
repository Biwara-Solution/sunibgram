'use client';

import Link from 'next/link';
import { List } from '@/components/admin/List';
import { EVENT_STATUS, Head, Label, shortTime, statusTexts } from '@/components/admin/parts';
import { useAdminList } from '@/hooks/useAdmin';
import { getEvents } from '@/lib/services/admin';

export default function AdminEventsPage() {
  return (
    <>
      <Head title="Events" />
      <List
        list={useAdminList('events', getEvents)}
        name={['event', 'events']}
        search="Search events"
        filter={{ label: 'Status', options: statusTexts(EVENT_STATUS) }}
        rowKey={(e) => e.id}
        empty="New ones show here, oldest first."
        columns={[
          {
            title: 'Event',
            width: 32,
            cell: (e) => (
              <>
                <Link href={`/admin/events/${e.id}`} className="adm-open">
                  {e.title}
                </Link>
                <small className="is-phone">{shortTime(e.start_time)}</small>
              </>
            ),
          },
          { title: 'Organiser', width: 24, wide: true, cell: (e) => e.organiser.username },
          { title: 'Starts', width: 17, wide: true, cell: (e) => shortTime(e.start_time) },
          { title: 'Kind', width: 12, wide: true, cell: (e) => (e.type === 'official' ? 'Official' : 'Unofficial') },
          { title: 'Status', width: 15, cell: (e) => <Label {...EVENT_STATUS[e.status]} /> },
        ]}
      />
    </>
  );
}
