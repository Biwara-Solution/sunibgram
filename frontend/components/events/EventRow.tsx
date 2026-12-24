import Link from 'next/link';
import type { ReactNode } from 'react';
import { clock, dayMonth, shortMonth, weekday } from '@/lib/eventTime';

interface EventRowProps {
  event: { title: string; location: string; start_time: string };
  href: string;
  /** The place and the time, or what happened to the event. */
  second?: ReactNode;
  third?: ReactNode;
  /** For a list of events: a taller row with the weekday. */
  full?: boolean;
  /** Sits at the end of the row. */
  action?: ReactNode;
}

/** The day in a small square, then the title, the place and the time. */
export function EventRow({ event, href, second, third, full, action }: EventRowProps) {
  const { title, location, start_time: start } = event;
  const link = (
    <Link href={href} className={full ? 'event-row is-full' : 'event-row'}>
      <span className="event-day">
        {parseInt(dayMonth(start))}
        <span>{shortMonth(start)}</span>
      </span>
      <span className="event-title">
        {title}
        <span>{second ?? (full ? [`${weekday(start)} ${clock(start)}`, location] : [location, clock(start)]).filter(Boolean).join(', ')}</span>
        {third && <span>{third}</span>}
      </span>
    </Link>
  );
  if (!full) return link;
  return (
    <div className="event-item">
      {link}
      {action}
    </div>
  );
}

export function EventsLoading() {
  return (
    <div role="status" aria-label="Loading events">
      {[0, 1, 2, 3].map((i) => (
        <div key={i} className="event-item">
          <div className="event-row is-full">
            <span className="bone" style={{ flex: 'none', width: 56, height: 60, borderRadius: 10 }} />
            <span style={{ flex: 1 }}>
              <span className="bone" style={{ width: '60%', height: 14 }} />
              <span className="bone" style={{ width: '78%', height: 12, marginTop: 10 }} />
            </span>
          </div>
        </div>
      ))}
    </div>
  );
}
