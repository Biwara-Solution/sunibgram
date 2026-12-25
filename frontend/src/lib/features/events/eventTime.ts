import { parseTime } from '#lib/platform/time/time.ts';

// Events follow the clock on campus, also for someone who is in another time zone.
const show = (options: Intl.DateTimeFormatOptions) => {
  const format = new Intl.DateTimeFormat('en-GB', { ...options, timeZone: 'Asia/Jakarta' });
  return (time: string) => format.format(parseTime(time.slice(0, 16)));
};

export const clock = show({ hour: '2-digit', minute: '2-digit' });
export const weekday = show({ weekday: 'long' });
export const dayMonth = show({ day: 'numeric', month: 'long' });
export const shortMonth = show({ month: 'short' });
const month = show({ month: 'long' });

/** The date and time on campus, written like the value of a date field: "2027-01-08T18:30". */
export const campusNow = () => new Date(Date.now() + 7 * 3_600_000).toISOString().slice(0, 16);

/** The value of a date field for a time from the server. */
export const toField = (time: string) => time.slice(0, 16).replace(' ', 'T');

export const isOver = (end: string) => toField(end) < campusNow();

const withYear = (text: string, time: string) =>
  time.slice(0, 4) === campusNow().slice(0, 4) ? text : `${text} ${time.slice(0, 4)}`;

export const longDay = (time: string) => withYear(`${weekday(time)} ${dayMonth(time)}`, time);

/** Two lines: the day and the hours, or the start and the end when they are on different days. */
export function whenLines(start: string, end: string): [string, string] {
  if (start.slice(0, 10) === end.slice(0, 10)) return [longDay(start), `${clock(start)} to ${clock(end)}`];
  return [`${longDay(start)}, ${clock(start)}`, `until ${longDay(end)}, ${clock(end)}`];
}

/** The title above a group of events in the calendar. */
export function eventGroup(start: string, isPast: boolean): string {
  const today = campusNow().slice(0, 10);
  const day = start.slice(0, 10);
  if (!isPast && day >= today) {
    const sunday = new Date(today);
    sunday.setUTCDate(sunday.getUTCDate() + ((7 - sunday.getUTCDay()) % 7));
    if (day <= sunday.toISOString().slice(0, 10)) return 'This week';
    if (day.slice(0, 7) === today.slice(0, 7)) return `Later in ${month(start)}`;
  }
  return withYear(month(start), start);
}
