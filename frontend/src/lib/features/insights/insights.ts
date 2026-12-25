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
