'use client';

import { isOver } from '@/lib/eventTime';
import type { EventItem, EventStatus } from '@/lib/services/events';
import { nameOf } from '@/lib/utils';
import { useAuthStore } from '@/stores/authStore';
import { EventRow } from './EventRow';
import { JoinButton } from './JoinButton';

/** What the organiser reads about an event that is not open yet. */
const REVIEW: Partial<Record<EventStatus, string>> = {
  pending: 'Waiting for review',
  revision: 'Changes needed',
  declined: 'Declined',
};

/** An event of the calendar, with the button to join it. */
export function CampusEventRow({ event }: { event: EventItem }) {
  const { id, type, status, organiser, going_count: going } = event;
  const isMine = useAuthStore((s) => s.user?.id) === organiser.user_id;
  const isCancelled = status === 'cancelled';
  const over = isOver(event.end_time);
  const review = isMine && REVIEW[status];
  return (
    <EventRow
      full
      event={event}
      href={`/events/${id}`}
      second={isCancelled ? <b className="is-bad">Cancelled by the organiser</b> : undefined}
      third={
        review ? (
          <b className={status === 'declined' ? 'is-bad' : undefined}>{review}</b>
        ) : isMine ? (
          `Your event, ${going ?? 0} going`
        ) : (
          `${nameOf(organiser.username)}, ${isCancelled ? type : over ? `${type}, over` : type}`
        )
      }
      action={!isMine && !isCancelled && !over && <JoinButton event={event} className="is-small" />}
    />
  );
}
