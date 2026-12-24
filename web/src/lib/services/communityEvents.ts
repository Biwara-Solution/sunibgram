import { api } from '../api.ts';
import type { FoundPage } from './explore.ts';
import { cursorQuery, type CursorParams } from './threads.ts';

export interface CommunityEventPerson {
  user_id: number;
  username: string;
  name: string;
  avatar_url?: string;
}

export interface CommunityEventComment {
  id: number;
  author: CommunityEventPerson;
  content: string;
  created_at: string;
}

export interface CommunityEventItem {
  id: number;
  title: string;
  location: string;
  /** As the clock shows it on campus: "2027-01-08 18:30:00". */
  start_time: string;
  end_time: string;
}

export interface CommunityEvent extends CommunityEventItem {
  community_id: number;
  created_by: CommunityEventPerson;
  description: string;
  banner_url?: string;
  invitees: CommunityEventPerson[];
  reaction_summary: { emoji: string; count: number }[];
  my_reaction?: string;
  pinned_comment?: CommunityEventComment | null;
  comment_count: number;
  is_admin: boolean;
}

export interface CommunityEventFields {
  title: string;
  description: string;
  location: string;
  /** The value of a date field: "2027-01-08T18:30". */
  start: string;
  end: string;
  /** Ids of everyone who is invited. */
  invited: number[];
  banner?: File;
  clearBanner: boolean;
}

export function getCommunityEvents(communityId: number, params: CursorParams, token: string): Promise<FoundPage<CommunityEventItem>> {
  return api.get(`/api/communities/${communityId}/community-events${cursorQuery(params)}`, token);
}

export function getCommunityEvent(id: number, token: string): Promise<CommunityEvent> {
  return api.get(`/api/community-events/${id}`, token);
}

function toForm(fields: CommunityEventFields): FormData {
  const form = new FormData();
  form.set('title', fields.title);
  form.set('description', fields.description);
  form.set('location', fields.location);
  form.set('start_time', fields.start);
  form.set('end_time', fields.end);
  // An empty value says that nobody is invited. Without the field the server keeps the old list.
  (fields.invited.length ? fields.invited : ['']).forEach((id) => form.append('invitee_user_ids', String(id)));
  if (fields.banner) form.set('banner', fields.banner);
  if (fields.clearBanner) form.set('clear_banner', 'true');
  return form;
}

export function createCommunityEvent(communityId: number, fields: CommunityEventFields, token: string): Promise<CommunityEvent> {
  return api.post(`/api/communities/${communityId}/community-events`, toForm(fields), token);
}

export function updateCommunityEvent(id: number, fields: CommunityEventFields, token: string): Promise<CommunityEvent> {
  return api.put(`/api/community-events/${id}`, toForm(fields), token);
}

export function deleteCommunityEvent(id: number, token: string): Promise<unknown> {
  return api.delete(`/api/community-events/${id}`, token);
}

/** The same emoji again takes the reaction back. */
export function reactToCommunityEvent(id: number, emoji: string, token: string): Promise<unknown> {
  return api.put(`/api/community-events/${id}/reaction`, { emoji }, token);
}

const comments = (id: number, commentId?: number) =>
  `/api/community-events/${id}/comments${commentId ? `/${commentId}` : ''}`;

/** Newest first. */
export function getCommunityEventComments(id: number, params: CursorParams, token: string): Promise<FoundPage<CommunityEventComment>> {
  return api.get(comments(id) + cursorQuery(params), token);
}

export function addCommunityEventComment(id: number, content: string, token: string): Promise<CommunityEventComment> {
  return api.post(comments(id), { content }, token);
}

export function editCommunityEventComment(id: number, commentId: number, content: string, token: string): Promise<CommunityEventComment> {
  return api.put(comments(id, commentId), { content }, token);
}

export function deleteCommunityEventComment(id: number, commentId: number, token: string): Promise<unknown> {
  return api.delete(comments(id, commentId), token);
}

export function pinCommunityEventComment(id: number, commentId: number, on: boolean, token: string): Promise<unknown> {
  const path = `${comments(id, commentId)}/pin`;
  return on ? api.post(path, undefined, token) : api.delete(path, token);
}
