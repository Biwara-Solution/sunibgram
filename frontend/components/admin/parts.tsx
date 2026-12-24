'use client';

import Link from 'next/link';
import { useEffect, useId, useRef, type ReactNode } from 'react';
import { X } from '@/components/ui/icons';
import { DialogShell } from '@/components/ui/Modal';
import { errorText } from '@/lib/errorText';
import type { FeedbackStatus, ReportStatus } from '@/lib/services/admin';
import type { EventStatus } from '@/lib/services/events';
import { parseTime } from '@/lib/utils';

let firstPage = true;

interface HeadProps {
  title: string;
  /** Under the title. */
  text?: string;
  /** Beside the title, for example a status. */
  label?: ReactNode;
  /** The list this page belongs to. */
  parent?: { href: string; label: string };
  children?: ReactNode;
}

export function Head({ title, text, label, parent, children }: HeadProps) {
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    document.title = `${title}, Sunibgram admin`;
  }, [title]);
  // After a page change the keyboard and the screen reader start at the title.
  useEffect(() => {
    if (!firstPage) heading.current?.focus({ preventScroll: true });
    firstPage = false;
  }, []);

  return (
    <header className="adm-head">
      <div>
        {parent && (
          <nav aria-label="Where you are">
            <Link href={parent.href}>{parent.label}</Link> / {title}
          </nav>
        )}
        <h1 ref={heading} tabIndex={-1}>
          {title}
          {label}
        </h1>
        {text && <p>{text}</p>}
      </div>
      {children}
    </header>
  );
}

interface Status {
  text: string;
  tone: 'yellow' | 'green' | 'red' | 'grey';
}

export const REPORT_STATUS: Record<ReportStatus, Status> = {
  pending: { text: 'Waiting', tone: 'yellow' },
  resolved: { text: 'Solved', tone: 'green' },
  rejected: { text: 'Rejected', tone: 'grey' },
};
export const EVENT_STATUS: Record<EventStatus, Status> = {
  pending: { text: 'Waiting', tone: 'yellow' },
  approved: { text: 'Approved', tone: 'green' },
  revision: { text: 'Changes asked', tone: 'grey' },
  declined: { text: 'Declined', tone: 'red' },
  cancelled: { text: 'Cancelled', tone: 'grey' },
};
export const FEEDBACK_STATUS: Record<FeedbackStatus, Status> = {
  open: { text: 'Open', tone: 'yellow' },
  planned: { text: 'Planned', tone: 'grey' },
  in_progress: { text: 'In progress', tone: 'grey' },
  resolved: { text: 'Solved', tone: 'green' },
  rejected: { text: 'Rejected', tone: 'grey' },
};

/** The choices of a filter. */
export const statusTexts = (statuses: Record<string, Status>) =>
  Object.fromEntries(Object.entries(statuses).map(([value, { text }]) => [value, text]));

export function Label({ text, tone }: Status) {
  return <span className={`adm-label is-${tone}`}>{text}</span>;
}

/** The server calls a student "user". */
export const roleLabel = (name: string) => (name === 'user' ? 'Student' : name.charAt(0).toUpperCase() + name.slice(1));

/** A box with a title and rows of facts, or any other content. */
export function Card({ title, facts, children }: { title: string; facts?: [string, ReactNode][]; children?: ReactNode }) {
  const id = useId();
  return (
    <section className="adm-card" aria-labelledby={id}>
      <h2 id={id}>{title}</h2>
      {children}
      {facts && (
        <dl>
          {facts.map(([name, value]) => (
            <div key={name}>
              <dt>{name}</dt>
              <dd>{value}</dd>
            </div>
          ))}
        </dl>
      )}
    </section>
  );
}

/** One record of a list, at the right side of the window. */
export function Sheet({ title, text, footer, onClose, children }: {
  title: string;
  text: string;
  footer?: ReactNode;
  onClose: () => void;
  children: ReactNode;
}) {
  const id = useId();
  return (
    <DialogShell labelledBy={id} className="adm-sheet" onClose={onClose}>
      <div>
        <header>
          <div>
            <h2 id={id}>{title}</h2>
            <p>{text}</p>
          </div>
          <button type="button" className="icon-button" aria-label="Close" onClick={onClose}>
            <X size={18} />
          </button>
        </header>
        <div className="adm-sheet-body">{children}</div>
        {footer && <footer>{footer}</footer>}
      </div>
    </DialogShell>
  );
}

/** Something did not load. What the reader typed or chose stays. */
export function Failed({ title, error, retry }: { title: string; error: unknown; retry: () => void }) {
  return (
    <div role="alert" className="adm-failed">
      <div>
        <b>{title}</b>
        <p>{errorText(error, 'The server did not answer.')}</p>
      </div>
      <button type="button" className="button is-small" onClick={retry}>
        Retry
      </button>
    </div>
  );
}

/** The content of a sheet or a page while it loads. */
export function Loading({ name }: { name: string }) {
  return (
    <div role="status">
      <span className="sr-only">Loading {name}</span>
      <span className="bone" style={{ height: 120 }} />
      <span className="bone" style={{ height: 200, marginTop: 12 }} />
    </div>
  );
}

const format = (options: Intl.DateTimeFormatOptions) => {
  const formatter = new Intl.DateTimeFormat('en-GB', { ...options, timeZone: 'Asia/Jakarta' });
  return (time: string) => formatter.format(parseTime(time.slice(0, 16)));
};

export const monthOf = format({ month: 'short', year: 'numeric' });
/** "23 December 2026 at 14:20", on the campus clock. */
export const exactTime = format({ day: 'numeric', month: 'long', year: 'numeric', hour: '2-digit', minute: '2-digit' });
export const shortTime = format({ day: 'numeric', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit' });
