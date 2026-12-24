import { api } from '../api.ts';
import type { FoundPage } from './explore.ts';
import { cursorQuery, type CursorParams, type ThreadListResponse } from './threads.ts';

export type EventType = 'official' | 'unofficial';
export type EventStatus = 'pending' | 'revision' | 'approved' | 'declined' | 'cancelled';

export interface EventCampus {
  id: number;
  name: string;
  region: string;
  is_all_regions: boolean;
}

export interface EventItem {
  id: string;
  title: string;
  description: string;
  location: string;
  type: EventType;
  status: EventStatus;
  /** As the clock shows it on campus: "2027-01-08 18:30:00". */
  start_time: string;
  end_time: string;
  banner_url?: string;
  audience: EventCampus[];
  organiser: { user_id: number; username: string };
  is_joined: boolean;
  /** Only the organiser gets it. */
  going_count?: number;
}

export interface EventDetail extends EventItem {
  docs: { name: string; url: string }[];
  /** What the admin wrote. Only the organiser gets it. */
  review_note?: string;
}

export interface EventFilters {
  when?: 'upcoming' | 'now' | 'past';
  show?: 'joined' | 'mine';
  /** Id of the campus. */
  campus?: string;
  q?: string;
}

export interface EventFields {
  title: string;
  description: string;
  location: string;
  type: EventType;
  /** The value of a date field: "2027-01-08T18:30". */
  start: string;
  end: string;
  campuses: number[];
  banner?: File;
  clearBanner: boolean;
  document?: File;
}

export function findEvents(filters: EventFilters, params: CursorParams, token: string): Promise<FoundPage<EventItem>> {
  return api.get(`/api/events${cursorQuery(params, { ...filters })}`, token);
}

export function getEvent(id: string, token: string): Promise<EventDetail> {
  return api.get(`/api/events/${id}`, token);
}

export function getEventPosts(id: string, params: CursorParams, token: string): Promise<ThreadListResponse> {
  return api.get(`/api/events/${id}/threads${cursorQuery(params)}`, token);
}

/** Creates an event, or changes the one with this id. */
export function saveEvent(id: string | undefined, fields: EventFields, token: string): Promise<EventItem> {
  const form = new FormData();
  form.set('title', fields.title);
  form.set('description', fields.description);
  form.set('location', fields.location);
  form.set('type', fields.type);
  form.set('start_time', fields.start);
  form.set('end_time', fields.end);
  fields.campuses.forEach((campus) => form.append('faculty_location_ids', String(campus)));
  if (fields.banner) form.set('banner', fields.banner);
  if (fields.clearBanner) form.set('clear_banner', 'true');
  if (fields.document) form.set('document', fields.document);
  return id ? api.put(`/api/events/${id}`, form, token) : api.post('/api/events', form, token);
}

export function deleteEvent(id: string, token: string): Promise<unknown> {
  return api.delete(`/api/events/${id}`, token);
}

export function joinEvent(id: string, on: boolean, token: string): Promise<unknown> {
  return on ? api.post(`/api/events/${id}/join`, undefined, token) : api.delete(`/api/events/${id}/leave`, token);
}

export function pinEventPost(id: string, postId: number, on: boolean, token: string): Promise<unknown> {
  return on
    ? api.post(`/api/events/${id}/threads/${postId}/pin`, undefined, token)
    : api.delete(`/api/events/${id}/threads/${postId}/unpin`, token);
}
