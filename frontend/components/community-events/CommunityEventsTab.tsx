'use client';

import { useState } from 'react';
import { EventRow } from '@/components/events/EventRow';
import { PeopleLoading } from '@/components/shared/PersonRow';
import { AlertTriangle, Calendar } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useCommunityEvents } from '@/hooks/useCommunityEvents';
import { CreateCommunityEventDialog } from './CreateCommunityEventDialog';

/** The events of a community. Members see the ones they were invited to. */
export function CommunityEventsTab({ communityId, isAdmin }: { communityId: number; isAdmin: boolean }) {
  const { data, isError, refetch } = useCommunityEvents(communityId);
  const [creating, setCreating] = useState(false);
  const events = data?.data ?? [];
  const create = isAdmin && (
    <button type="button" className={events.length ? 'button is-small' : 'button is-solid'} onClick={() => setCreating(true)}>
      Create event
    </button>
  );
  return (
    <>
      {!data && isError ? (
        <Empty icon={<AlertTriangle size={26} />} title="Couldn't load the events">
          <button type="button" className="button is-solid" onClick={() => void refetch()}>
            Try again
          </button>
        </Empty>
      ) : !data ? (
        <PeopleLoading />
      ) : events.length === 0 ? (
        <Empty
          icon={<Calendar size={26} />}
          title="No events yet"
          text={isAdmin ? 'Create one, and invite the people who should come.' : 'Events an admin invites you to show here.'}
        >
          {create}
        </Empty>
      ) : (
        <>
          {create && (
            <header className="search-title">
              <h2>Events</h2>
              {create}
            </header>
          )}
          <ul>
            {events.map(({ id, title, location, start_time, end_time }) => (
              <li key={id}>
                <EventRow
                  full
                  href={`/community-events/${id}`}
                  // Safari reads a time only with the T in it.
                  event={{ id, title, location, startTime: start_time.replace(' ', 'T'), endTime: end_time?.replace(' ', 'T') }}
                />
              </li>
            ))}
          </ul>
        </>
      )}
      {creating && <CreateCommunityEventDialog open onOpenChange={setCreating} communityId={communityId} />}
    </>
  );
}
