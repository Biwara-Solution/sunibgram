import Link from 'next/link';
import type { EventItem } from '@/lib/services/events';

/** The day in a small square, then the title, the place and the time. */
export function EventRow({ event }: { event: Pick<EventItem, 'id' | 'title' | 'location' | 'startTime'> }) {
  const start = event.startTime ? new Date(event.startTime) : null;
  const time = start?.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
  return (
    <Link href={`/events/${event.id}`} className="event-row">
      {start && (
        <span className="event-day">
          {start.getDate()}
          <span>{start.toLocaleDateString('en-GB', { month: 'short' })}</span>
        </span>
      )}
      <span style={{ minWidth: 0, fontSize: 14.5, fontWeight: 600, lineHeight: '19px' }}>
        {event.title}
        <span style={{ display: 'block', color: 'var(--ter)', fontSize: 13, fontWeight: 400 }}>
          {[event.location, time].filter(Boolean).join(', ')}
        </span>
      </span>
    </Link>
  );
}
