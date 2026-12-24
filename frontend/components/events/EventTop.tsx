import Link from 'next/link';
import type { ReactNode } from 'react';
import { CalendarDays, FileText, MapPin } from '@/components/ui/icons';
import { PostText } from '@/components/post/PostParts';
import { whenLines } from '@/lib/eventTime';
import { photoSizes } from '@/lib/photo';
import { nameOf } from '@/lib/utils';

interface EventRowProps {
  icon: ReactNode;
  title: ReactNode;
  text?: ReactNode;
  action?: ReactNode;
}

/** One fact about an event. */
export function EventFact({ icon, title, text, action }: EventRowProps) {
  return (
    <div className="event-fact">
      {icon}
      <p>
        <b>{title}</b>
        {text}
      </p>
      {action}
    </div>
  );
}

/** Who made an event. An account that is gone has no profile to open. */
export function PersonLink({ id, name }: { id: number; name: string }) {
  if (!name) return nameOf(name);
  return (
    <Link href={`/profile/${id}`} className="link">
      {name}
    </Link>
  );
}

interface EventTopProps {
  event: { title: string; description: string; location: string; start_time: string; end_time: string; banner_url?: string };
  /** Who made it, and for whom. */
  by: ReactNode;
  /** Something the reader has to know first, for example that it is cancelled. */
  notice?: ReactNode;
  campus?: string;
  docs?: { name: string; url: string }[];
  /** More facts, under the place. */
  facts?: ReactNode;
  /** The buttons. */
  children?: ReactNode;
}

/** The top of the page of an event, on campus or in a community. */
export function EventTop({ event, by, notice, campus, docs = [], facts, children }: EventTopProps) {
  const [when, until] = whenLines(event.start_time, event.end_time);
  return (
    <section>
      {event.banner_url && (
        // eslint-disable-next-line @next/next/no-img-element
        <img
          src={event.banner_url}
          srcSet={photoSizes(event.banner_url)}
          sizes="(max-width: 639px) 100vw, 620px"
          alt=""
          width={640}
          height={190}
          fetchPriority="high"
          className="event-poster"
        />
      )}
      <div className="event-head">
        <h2>{event.title}</h2>
        <p>{by}</p>
      </div>
      {notice}
      <EventFact icon={<CalendarDays size={20} />} title={when} text={until} />
      {(event.location || campus) && (
        <EventFact icon={<MapPin size={20} />} title={event.location || campus} text={event.location && campus} />
      )}
      {docs.map((doc) => (
        <EventFact
          key={doc.url}
          icon={<FileText size={20} />}
          title={doc.name}
          text="Added by the organiser"
          action={
            <a href={doc.url} target="_blank" rel="noopener noreferrer" className="button is-small" aria-label={`Open ${doc.name}`}>
              Open
            </a>
          }
        />
      ))}
      {facts}
      <div className="event-text">
        {event.description && <PostText text={event.description} full />}
        {children}
      </div>
    </section>
  );
}

export function EventPageLoading() {
  return (
    <div role="status" aria-label="Loading event">
      <div className="event-head">
        <span className="bone" style={{ width: 240, height: 28 }} />
        <span className="bone" style={{ width: 160, height: 14, marginTop: 10 }} />
      </div>
      {[150, 190].map((width) => (
        <div key={width} className="event-fact">
          <span className="bone" style={{ width: 20, height: 20 }} />
          <p>
            <span className="bone" style={{ width, height: 14 }} />
            <span className="bone" style={{ width: 90, height: 12, marginTop: 8 }} />
          </p>
        </div>
      ))}
    </div>
  );
}
