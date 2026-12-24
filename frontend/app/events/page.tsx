'use client';

import dynamic from 'next/dynamic';
import Link from 'next/link';
import { useRouter, useSearchParams } from 'next/navigation';
import { Suspense, useState } from 'react';
import { CampusEventRow } from '@/components/events/CampusEventRow';
import { EventsLoading } from '@/components/events/EventRow';
import { Page } from '@/components/layout/Page';
import { EndlessList } from '@/components/shared/EndlessList';
import { Calendar, Plus } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useEvents } from '@/hooks/useEvents';
import { useFacultyLocations } from '@/hooks/useFacultyLocations';
import { eventGroup } from '@/lib/eventTime';
import type { EventFilters } from '@/lib/services/events';

const EventForm = dynamic(() => import('@/components/events/EventForm').then((m) => m.EventForm), { ssr: false });

const TABS = { upcoming: 'Coming up', now: 'Now', past: 'Past' };
type When = keyof typeof TABS;

const SHOW = { '': 'All events', joined: 'Joined events', mine: 'Your events' };
type Show = keyof typeof SHOW;

const NOTHING: Record<When, [title: string, text: string]> = {
  upcoming: ['Nothing planned yet', 'Be the first to put something on the calendar.'],
  now: ['Nothing right now', 'Events show here while they are going on.'],
  past: ['No past events', 'Events move here when they are over.'],
};

function address({ when, show, campus }: { when: When; show: Show; campus: string }) {
  const query = new URLSearchParams();
  if (when !== 'upcoming') query.set('tab', when);
  if (show) query.set('show', show);
  if (campus) query.set('campus', campus);
  return query.size ? `/events?${query}` : '/events';
}

function Events() {
  const router = useRouter();
  const params = useSearchParams();
  const { data: campuses = [] } = useFacultyLocations();
  const [creating, setCreating] = useState(false);
  const create = () => setCreating(true);

  const tab = params.get('tab') ?? '';
  const asked = params.get('show') ?? '';
  const when = tab in TABS ? (tab as When) : 'upcoming';
  const show = asked in SHOW ? (asked as Show) : '';
  const campus = params.get('campus') ?? '';
  const go = (change: Partial<{ show: Show; campus: string }>) =>
    router.replace(address({ when, show, campus, ...change }), { scroll: false });

  return (
    <Page
      title="Events"
      extra={
        <button type="button" className="button is-small" onClick={create}>
          <Plus size={18} />
          Create
        </button>
      }
      phoneExtra={
        <button type="button" className="icon-button" aria-label="Create an event" onClick={create}>
          <Plus size={22} />
        </button>
      }
    >
      <nav className="tabs" aria-label="Events">
        {(Object.keys(TABS) as When[]).map((other) => (
          <Link
            key={other}
            replace
            scroll={false}
            href={address({ when: other, show, campus })}
            aria-current={when === other ? 'page' : undefined}
          >
            {TABS[other]}
          </Link>
        ))}
      </nav>
      <div className="event-filters">
        <label className="field">
          Show
          <select value={show} onChange={(e) => go({ show: e.target.value as Show })}>
            {Object.entries(SHOW).map(([value, label]) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          Campus
          {/* The key fills in the chosen campus when the list arrives. */}
          <select key={campuses.length} value={campus} onChange={(e) => go({ campus: e.target.value })}>
            <option value="">All campuses</option>
            {campuses.map(({ id, name }) => (
              <option key={id} value={id}>
                {name}
              </option>
            ))}
          </select>
        </label>
      </div>
      <List key={`${when} ${show} ${campus}`} when={when} show={show || undefined} campus={campus} onCreate={create} />
      {creating && <EventForm onClose={() => setCreating(false)} onSaved={({ id }) => router.push(`/events/${id}`)} />}
    </Page>
  );
}

function List({ onCreate, ...filters }: EventFilters & { when: When; onCreate: () => void }) {
  const { when, show, campus } = filters;
  const [title, text] =
    show === 'joined'
      ? ['No joined events', 'Events you join show here, with a reminder the day before.']
      : show === 'mine'
        ? ['No events from you', 'Create one, and it shows here with the number of people going.']
        : campus
          ? ['Nothing at this campus', 'Look at the other campuses too.']
          : NOTHING[when];
  return (
    <EndlessList
      query={useEvents(filters)}
      id={(event) => event.id}
      row={(event) => <CampusEventRow event={event} />}
      group={when === 'now' ? undefined : (event) => eventGroup(event.start_time, when === 'past')}
      loading={<EventsLoading />}
      empty={
        <Empty icon={show ? undefined : <Calendar size={26} />} title={title} text={text}>
          {show === 'joined' || (campus && show !== 'mine') ? (
            <Link href={address({ when, show: '', campus: '' })} className="button">
              Show all events
            </Link>
          ) : (
            when !== 'past' && (
              <button type="button" className="button is-solid" onClick={onCreate}>
                Create an event
              </button>
            )
          )}
        </Empty>
      }
    />
  );
}

export default function EventsPage() {
  return (
    <Suspense>
      <Events />
    </Suspense>
  );
}
