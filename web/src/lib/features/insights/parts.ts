import { parseTime } from '#lib/platform/time/time.ts';

export const exact = (n: number) => n.toLocaleString('en-GB');

export const since = (date: string) =>
  `Counted since ${parseTime(date).toLocaleDateString('en-GB', { day: 'numeric', month: 'long' })}`;
