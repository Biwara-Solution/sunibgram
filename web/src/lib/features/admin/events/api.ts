import { getPage, type ListView } from '#lib/features/admin/lists.ts';
import type { EventItem, EventDetail } from '#lib/features/events/event.ts';
import { api } from '#lib/platform/api/api.ts';

export interface EventToReview extends EventDetail {
  /** Changes with every edit. An approval counts only for the version that was read. */
  version: number;
  /** Earlier answers of admins, newest last. */
  notes?: { revision_number: number; notes: string; admin_name: string; created_at: string }[];
}

export const getEvents = (view: ListView, token: string) =>
  getPage<EventItem>('/api/events/admin', view, token, { q: 'name', filter: 'status' });

export const getEventToReview = (id: string, token: string): Promise<EventToReview> => api.get(`/api/events/${id}`, token);

export type EventAnswer = 'approve' | 'decline' | 'revision';

export const answerEvent = ({ id, version }: EventToReview, answer: EventAnswer, note: string, token: string): Promise<unknown> =>
  api.patch(`/api/events/${id}/${answer}`, answer === 'approve' ? { version } : answer === 'decline' ? { reason: note } : { note }, token);
