import Link from 'next/link';
import type { EventItem } from '@/lib/services/events';

interface EventRowProps {
  event: Pick<EventItem, 'title' | 'location' | 'startTime'> & Partial<Pick<EventItem, 'endTime' | 'type'>> & { id: string | number };
  /** For an event that has another page than /events/id. */
  href?: string;
  /** For a list of events: the weekday, who runs it, and whether it is over. */
  full?: boolean;
}

/** The day in a small square, then the title, the place and the time. */
export function EventRow({ event, href = `/events/${event.id}`, full }: EventRowProps) {
  const start = event.startTime ? new Date(event.startTime) : null;
  const time = start?.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
  const weekday = start?.toLocaleDateString('en-GB', { weekday: 'long' });
  const isOver = !!event.endTime && new Date(event.endTime) < new Date();
  const kind = event.type && (event.type === 'official' ? 'Official' : 'Unofficial');
  const notes = kind && isOver ? `${kind}, over` : kind || (isOver && 'Over');
  return (
    <Link href={href} className={full ? 'event-row is-full' : 'event-row'}>
      {start && (
        <span className="event-day">
          {start.getDate()}
          <span>{start.toLocaleDateString('en-GB', { month: 'short' })}</span>
        </span>
      )}
      <span className="event-title">
        {event.title}
        <span>{(full ? [`${weekday} ${time}`, event.location] : [event.location, time]).filter(Boolean).join(', ')}</span>
        {full && notes && <span>{notes}</span>}
      </span>
    </Link>
  );
}
