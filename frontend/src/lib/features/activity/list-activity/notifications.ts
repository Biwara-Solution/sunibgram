import { api } from '#lib/platform/api/api.ts';
import type { CursorParams } from '#lib/platform/lists/cursor.ts';

export type ActivityFilter = 'follows' | 'replies' | 'mentions' | 'quotes' | 'reposts' | 'communities';

export type ActivityType =
  | 'like'
  | 'repost'
  | 'comment'
  | 'mention'
  | 'quote'
  | 'follow'
  | 'follow_request'
  | 'follow_accepted'
  | 'community_request'
  | 'community_accepted'
  | 'community_event_invite'
  | 'community_event_mention'
  | 'event_reminder'
  | 'event_cancelled'
  | 'event_approved'
  | 'event_revision'
  | 'event_declined'
  | 'post_removed';

export interface ActivityItem {
  id: number;
  type: ActivityType;
  /** The post, community or event it is about. */
  reference_id: number;
  created_at: string;
  is_new: boolean;
  actor: {
    user_id: number;
    username: string;
    avatar_url: string;
    is_private: boolean;
    is_following: boolean;
  };
  /** More people who liked or reposted the same post. */
  others: number;
  /** Of the post. */
  text?: string;
  has_media?: boolean;
  /** Of the community or the event, or why a post was removed. */
  title?: string;
  /** Set for an event on campus. */
  event_id?: string;
  event_start?: string;
}

export interface ActivityPage {
  data: ActivityItem[];
  meta: { next_cursor?: string; new_since: number };
}

export function getActivity(
  filter: ActivityFilter | null,
  newSince: number | undefined,
  { cursor, limit = 20 }: CursorParams,
  token: string,
): Promise<ActivityPage> {
  const query = new URLSearchParams({ limit: String(limit) });
  if (filter) query.set('filter', filter);
  if (cursor) query.set('cursor', cursor);
  if (newSince) query.set('new_since', String(newSince));
  return api.get<ActivityPage>(`/api/notifications?${query}`, token);
}

export async function getNewActivityCount(token: string): Promise<number> {
  return (await api.get<{ count: number }>('/api/notifications/new-count', token)).count;
}

export function markActivityRead(token: string): Promise<unknown> {
  return api.post('/api/notifications/read', undefined, token);
}

export function removeActivity(id: number, token: string): Promise<unknown> {
  return api.delete(`/api/notifications/${id}`, token);
}
