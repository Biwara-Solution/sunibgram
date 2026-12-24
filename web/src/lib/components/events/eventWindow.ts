import { z } from 'zod';
import { campusNow } from '#lib/eventTime.ts';

export const rules = {
  title: z.string().trim().min(1, 'Add a title.').max(255, 'A title can have 255 characters at most.'),
  start: z.string().min(1, 'Add the start.'),
  location: z.string().trim().max(255, 'A place can have 255 characters at most.'),
  description: z.string().trim().max(2000, 'This can have 2,000 characters at most.'),
};

/** What is wrong with the end of an event that starts at `start`. */
export function endProblem(end: string, start: string) {
  if (!end) return 'Add the end.';
  if (end <= start) return 'Ends before it starts.';
  if (end < campusNow()) return 'This time is over.';
}

export type Values = Record<'title' | 'start' | 'end' | 'location' | 'description', string>;

export type EventBasics = Values & { banner?: File; clearBanner: boolean };
