'use client';

import dynamic from 'next/dynamic';
import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { EventRow, EventsLoading } from '@/components/events/EventRow';
import { EndlessList } from '@/components/shared/EndlessList';
import { Calendar } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useCommunityEvents } from '@/hooks/useCommunityEvents';
import { eventGroup, isOver } from '@/lib/eventTime';
import type { Community } from '@/lib/services/communities';

const CommunityEventForm = dynamic(() => import('./CommunityEventForm').then((m) => m.CommunityEventForm), { ssr: false });

/** The events of a community. Members see the ones they were invited to. */
export function CommunityEventsTab({ community, isAdmin }: { community: Community; isAdmin: boolean }) {
  const router = useRouter();
  const query = useCommunityEvents(community.community_id);
  const [creating, setCreating] = useState(false);
  const hasEvents = !!query.data?.pages[0].data.length;
  const create = isAdmin && (
    <button type="button" className={hasEvents ? 'button is-small' : 'button is-solid'} onClick={() => setCreating(true)}>
      Create an event
    </button>
  );
  return (
    <>
      {create && hasEvents && <div className="event-create">{create}</div>}
      <EndlessList
        query={query}
        id={(event) => event.id}
        row={(event) => <EventRow full event={event} href={`/community-events/${event.id}`} />}
        group={(event) => (isOver(event.end_time) ? 'Over' : eventGroup(event.start_time, false))}
        loading={<EventsLoading />}
        empty={
          <Empty
            icon={<Calendar size={26} />}
            title="No events yet"
            text={isAdmin ? 'Create one, and invite the people who should come.' : 'Events an admin invites you to show here.'}
          >
            {create}
          </Empty>
        }
      />
      {creating && (
        <CommunityEventForm
          community={community}
          onClose={() => setCreating(false)}
          onSaved={({ id }) => router.push(`/community-events/${id}`)}
        />
      )}
    </>
  );
}
