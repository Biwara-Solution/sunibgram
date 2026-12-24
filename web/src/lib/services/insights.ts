import { api } from '../api.ts';

export type ViewPlace = 'for_you' | 'following' | 'faculty' | 'profile' | 'search' | 'other';

export interface Insights {
  has_posts: boolean;
  views: number;
  /** The same number of days before. Null when views were not counted yet for all of them. */
  views_before: number | null;
  /** Set when counting views began inside the period. */
  counted_since: string | null;
  places: Partial<Record<ViewPlace, number>>;
  most_viewed: { id: number; content: string; created_at: string; views: number }[];
  repliers: number;
  likes: number;
  reposts: number;
  new_followers: number;
}

export interface PostInsights {
  views: number;
  profile_visits: number;
  follows: number;
  /** Set when the post is older than counting. */
  counted_since: string | null;
}

export function getInsights(days: number, token: string): Promise<Insights> {
  return api.get<Insights>(`/api/insights?days=${days}`, token);
}

export function getPostInsights(id: number, token: string): Promise<PostInsights> {
  return api.get<PostInsights>(`/api/insights/posts/${id}`, token);
}

/** Counts that the reader opened the author's profile from a post, or followed them from it. */
export function visitFromPost(id: number, followed: boolean, token: string): Promise<void> {
  return api.post<void>(`/api/threads/${id}/visit${followed ? '?followed=true' : ''}`, undefined, token);
}
