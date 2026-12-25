import type { FeedbackStatus } from '#lib/features/admin/feedback/api.ts';
import type { ReportStatus } from '#lib/features/admin/reports/api.ts';
import type { EventStatus } from '#lib/features/events/event.ts';
import { parseTime } from '#lib/platform/time/time.ts';

export interface Status {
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

/** The server calls a student "user". */
export const roleLabel = (name: string) => (name === 'user' ? 'Student' : name.charAt(0).toUpperCase() + name.slice(1));

const format = (options: Intl.DateTimeFormatOptions) => {
  const formatter = new Intl.DateTimeFormat('en-GB', { ...options, timeZone: 'Asia/Jakarta' });
  return (time: string) => formatter.format(parseTime(time.slice(0, 16)));
};

export const monthOf = format({ month: 'short', year: 'numeric' });

/** "23 December 2026 at 14:20", on the campus clock. */
export const exactTime = format({ day: 'numeric', month: 'long', year: 'numeric', hour: '2-digit', minute: '2-digit' });

export const shortTime = format({
  day: 'numeric',
  month: 'short',
  year: 'numeric',
  hour: '2-digit',
  minute: '2-digit',
});
