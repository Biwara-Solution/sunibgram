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
