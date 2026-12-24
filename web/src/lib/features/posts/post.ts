/**
 * Max thread/reply content length, in characters (Unicode code points).
 * Mirrors the backend limit enforced in
 * backend/application/usecase/thread/thread_service_command.go
 * (utf8.RuneCountInString > THREAD_CONTENT_MAX). Keep both in sync.
 */
export const THREAD_CONTENT_MAX = 500;

export type FormattedTime = string;

export interface ThreadMessageResponse {
  message: string;
}

export interface ThreadMediaResponse {
  media_id: number;
  url: string;
  /** Missing for videos and for photos from before sizes were stored. */
  width?: number;
  height?: number;
}

export interface PollOptionResponse {
  option_id: number;
  label: string;
  image_url?: string;
  vote_count: number;
  percent: number;
}

export interface PollResponse {
  poll_id: number;
  question?: string;
  ends_at: FormattedTime;
  total_votes: number;
  expired: boolean;
  user_voted_option_id?: number | null;
  options: PollOptionResponse[];
}

export interface FeedAuthorFaculty {
  faculty_id: number;
  faculty_name: string;
}

export interface FeedAuthor {
  id: number;
  name: string;
  username: string;
  avatar_url?: string | null;
  faculty?: FeedAuthorFaculty;
}

export interface FeedStats {
  likes: number;
  reposts: number;
  bookmarks: number;
  comments: number;
  shares: number;
}

export interface FeedCommunity {
  id: number;
  name: string;
}

/** The post under the words of a quote. Without `post` it is deleted, or the reader may not see it. */
export interface FeedQuote {
  id: number;
  deleted?: boolean;
  post?: FeedParentContext;
}

export interface FeedParentContext {
  id: number;
  parent_id: number | null;
  root_id: number | null;
  community?: FeedCommunity;
  author: FeedAuthor;
  content: string;
  media: ThreadMediaResponse[];
  poll?: PollResponse;
  stats: FeedStats;
  created_at: FormattedTime;
  updated_at: FormattedTime;
  reply_permission?: string;
  quote?: FeedQuote;
}

export interface FeedReason {
  kind: '' | 'replies' | 'community' | 'following' | 'friends' | 'faculty' | 'popular' | 'new';
  /** With 'friends': how many people the reader follows liked it. */
  count?: number;
}

export interface FeedItemResponse {
  type: string;
  parent_context?: FeedParentContext;
  id: number;
  parent_id: number | null;
  root_id: number | null;
  event_id?: string;
  event_name?: string;
  community?: FeedCommunity;
  content: string;
  created_at: FormattedTime;
  updated_at: FormattedTime;
  time_ago: string;
  action_at?: FormattedTime;
  /** For You only: why this post is here. */
  reason?: FeedReason;
  reposted_at?: FormattedTime;
  reposted_by_id?: number;
  reposted_by_username?: string;
  reposted_by_name?: string;
  original_thread_id?: number;
  author: FeedAuthor;
  stats: FeedStats;
  media: ThreadMediaResponse[];
  poll?: PollResponse;
  quote?: FeedQuote;
  is_liked?: boolean;
  is_bookmarked?: boolean;
  is_reposted?: boolean;
  /** On top of its author's profile. Only told to the author, and on that profile. */
  is_pin?: boolean;
  /** The reader follows the author. */
  is_following?: boolean;
  /** The author chose who can reply, and the reader is not one of them. */
  cannot_reply?: boolean;
  /** Only in the app: the reader hid the post, or muted or blocked its author. */
  folded?: 'hide' | 'mute' | 'block';
  /** Set while a 24-hour post is up. Only its author gets the numbers in `stats`. */
  ends_at?: FormattedTime;
  /** Only in the archive: who put the post there. "day" is a post that was up for 24 hours. */
  archive_rule?: 'author' | 'age' | 'day';
  pinned_by_admin?: boolean;
  /** Only on the first post of an event. */
  pinned_by_event_admin?: boolean;
  reply_permission?: string;
}

export interface PostListMeta {
  /** Missing on the last page. */
  next_cursor?: string;
  /** For You, first page only: the newest post at that moment. Later posts count as new. */
  last_id?: number;
}

export interface PaginatedFeedResponse {
  data: FeedItemResponse[];
  meta: PostListMeta;
}

export type ThreadListResponse = PaginatedFeedResponse;

export type ThreadItem = FeedItemResponse;

/** What the server says about a post that the reader may not open. */
export interface HiddenPost {
  reason: 'private' | 'members' | 'banned' | 'muted' | 'ended';
  user_id: number;
  username: string;
  community_id?: number;
  community_name?: string;
}
