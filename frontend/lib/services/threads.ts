import { api } from '../api';
import type { FollowUser } from './follows';
import type { ViewPlace } from './insights';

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

export interface PaginationParams {
  page?: number;
  limit?: number;
  /** Optional free-text filter (server-side search). */
  q?: string;
}

/** How to read a list of posts: start at the top, or continue where the last page ended. */
export interface CursorParams {
  cursor?: string;
  limit?: number;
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

export interface ThreadResponse {
  thread_id: number;
  user_id: number;
  username: string;
  content: string;
  parent_id: number | null;
  root_id: number | null;
  media: ThreadMediaResponse[];
  poll?: PollResponse;
  like_count: number;
  repost_count: number;
  bookmark_count: number;
  comment_count: number;
  reposted_at?: FormattedTime;
  reposted_by_id?: number;
  reposted_by_username?: string;
  reposted_by_name?: string;
  created_at: FormattedTime;
  updated_at: FormattedTime;
  reply_permission?: string;
}

export interface PaginatedThreadsResponse {
  data: ThreadResponse[];
  total: number;
  page: number;
  limit: number;
}

export interface ReplyResponse {
  parent: ThreadResponse | null;
  reply: ThreadResponse;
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

/** Someone who liked or reposted a post. */
export interface Reaction extends FollowUser {
  liked: boolean;
  reposted: boolean;
}

/** `quotes` is only on the first page. */
export interface ReactionPage {
  data: Reaction[];
  meta: { next_cursor?: string; quotes?: number };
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

export interface SeenPost {
  id: number;
  /** 0 means scrolled past. */
  seconds: number;
  from: ViewPlace;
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

export interface FeedMeta {
  total: number;
  page: number;
  limit: number;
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

export interface ThreadPollOptionInput {
  label: string;
  image?: File | null;
}

export interface ThreadPollInput {
  question?: string;
  options: ThreadPollOptionInput[];
  durationSeconds: number;
}

export interface ThreadMutationParams {
  content: string;
  files?: File[];
  parentId?: number | string;
  quoteId?: number;
  keepMediaIds?: number[];
  isPrivate?: boolean;
  poll?: ThreadPollInput;
  replyPermission?: string;
  eventId?: string;
  /** Up for 24 hours, then only in the author's archive. */
  day?: boolean;
}

export function cursorQuery(params: CursorParams = {}, extra: Record<string, string | undefined> = {}): string {
  const search = new URLSearchParams();
  for (const [name, value] of Object.entries(extra)) if (value) search.set(name, value);
  if (params.cursor) search.set('cursor', params.cursor);
  if (params.limit) search.set('limit', String(params.limit));
  const query = search.toString();
  return query ? `?${query}` : '';
}

function buildThreadFormData(params: ThreadMutationParams): FormData {
  const formData = new FormData();
  formData.append('content', params.content);
  if (params.parentId !== undefined) {
    formData.append('parent_id', String(params.parentId));
  }
  if (params.quoteId !== undefined) {
    formData.append('quote_id', String(params.quoteId));
  }
  if (params.keepMediaIds !== undefined) {
    formData.append('keep_media_ids', params.keepMediaIds.join(','));
  }
  if (params.isPrivate !== undefined) {
    formData.append('is_private', String(params.isPrivate));
  }
  if (params.replyPermission && !params.parentId) {
    formData.append('reply_permission', params.replyPermission);
  }
  if (params.eventId !== undefined) {
    formData.append('event_id', params.eventId);
  }
  if (params.day) formData.append('day', 'true');
  params.files?.forEach((file) => {
    formData.append('files', file);
  });
  if (params.poll) {
    formData.append('poll_question', params.poll.question?.trim() ?? '');
    formData.append('poll_duration_seconds', String(params.poll.durationSeconds));
    params.poll.options.forEach((option) => {
      formData.append('poll_options', option.label);
    });
    const optionImages = params.poll.options.map((option) => option.image).filter((image): image is File => image instanceof File);
    if (optionImages.length === params.poll.options.length) {
      optionImages.forEach((image) => {
        formData.append('poll_option_images', image);
      });
    }
  }
  return formData;
}

export function getThreads(params: CursorParams = {}, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads${cursorQuery(params)}`, token);
}

export interface FeedNewCountResponse {
  count: number;
}

/** How many posts came after sinceId, up to 100. */
export function getFeedNewCount(sinceId: number, token: string): Promise<FeedNewCountResponse> {
  return api.get<FeedNewCountResponse>(`/api/threads/feed/new-count?since_id=${sinceId}`, token);
}

export function getFollowingThreads(
  params: CursorParams = {},
  token: string
): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/following${cursorQuery(params)}`, token);
}

export function getFacultyThreads(
  facultyId: number | string,
  params: CursorParams = {},
  token: string
): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/faculty${cursorQuery(params, { faculty_id: String(facultyId) })}`, token);
}

export function getMyThreads(userId: number | string, params: CursorParams = {}, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/user/${userId}${cursorQuery(params)}`, token);
}

export function getMyReplies(userId: number | string, params: CursorParams = {}, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/user/${userId}/replies${cursorQuery(params)}`, token);
}

export function getReposts(userId: number | string, params: CursorParams = {}, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/user/${userId}/reposts${cursorQuery(params)}`, token);
}

export interface MediaPage {
  data: { thread_id: number; media: ThreadMediaResponse[] }[];
  meta: { next_cursor?: string };
}

export function getUserMedia(userId: number | string, params: CursorParams = {}, token: string): Promise<MediaPage> {
  return api.get<MediaPage>(`/api/threads/user/${userId}/media${cursorQuery(params)}`, token);
}

export function getThread(id: number | string, token: string): Promise<ThreadResponse> {
  return api.get<ThreadResponse>(`/api/threads/${id}`, token);
}

export function getThreadFeed(id: number | string, token: string): Promise<FeedItemResponse> {
  return api.get<FeedItemResponse>(`/api/threads/${id}`, token);
}

export type ReplySort = 'top' | 'recent';

/** What the server says about a post that the reader may not open. */
export interface HiddenPost {
  reason: 'private' | 'members' | 'banned' | 'muted' | 'ended';
  user_id: number;
  username: string;
  community_id?: number;
  community_name?: string;
}

export function getThreadChain(
  id: number | string,
  sort: ReplySort,
  params: CursorParams = {},
  token: string
): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/${id}/chain${cursorQuery(params, { sort })}`, token);
}

/** Returns the new post, or only its id when the server could not read it back yet. */
export function getReactions(id: number, kind: string, params: CursorParams, token: string): Promise<ReactionPage> {
  return api.get<ReactionPage>(`/api/threads/${id}/reactions${cursorQuery(params, { kind })}`, token);
}

export function getQuotes(id: number, params: CursorParams, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/${id}/quotes${cursorQuery(params)}`, token);
}

export function createPost(
  { communityId, ...params }: ThreadMutationParams & { communityId?: number },
  token: string
): Promise<ThreadItem | { id: number }> {
  const path = communityId ? `/api/communities/${communityId}/threads` : '/api/threads';
  return api.post(path, buildThreadFormData(params), token);
}

export function voteOnPoll(
  id: number | string,
  optionId: number,
  token: string
): Promise<ThreadMessageResponse> {
  return api.post<ThreadMessageResponse>(`/api/threads/${id}/poll/vote`, { option_id: optionId }, token);
}

export function updateThread(
  id: number | string,
  params: ThreadMutationParams,
  token: string
): Promise<ThreadMessageResponse> {
  return api.put<ThreadMessageResponse>(`/api/threads/${id}`, buildThreadFormData(params), token);
}

export function deleteThread(id: number | string, token: string): Promise<ThreadMessageResponse> {
  return api.delete<ThreadMessageResponse>(`/api/threads/${id}`, token);
}

/** Who can reply to a post outside a community. In a community its members can. */
export const REPLY_CHOICES = [
  { value: 'EVERYONE', label: 'Anyone can reply' },
  { value: 'FOLLOWING', label: 'People you follow can reply' },
  { value: 'MUTUAL', label: 'People who follow you back can reply' },
];

export function updateReplyPermission(
  id: number | string,
  replyPermission: string,
  token: string
): Promise<ThreadMessageResponse> {
  return api.patch<ThreadMessageResponse>(`/api/threads/${id}/reply-permission`, { reply_permission: replyPermission }, token);
}

export function likeThread(id: number | string, token: string): Promise<ThreadMessageResponse> {
  return api.post<ThreadMessageResponse>(`/api/threads/${id}/like`, undefined, token);
}

export function unlikeThread(id: number | string, token: string): Promise<ThreadMessageResponse> {
  return api.delete<ThreadMessageResponse>(`/api/threads/${id}/unlike`, token);
}

export function bookmarkThread(id: number | string, token: string): Promise<ThreadMessageResponse> {
  return api.post<ThreadMessageResponse>(`/api/threads/${id}/bookmark`, undefined, token);
}

export function unbookmarkThread(id: number | string, token: string): Promise<ThreadMessageResponse> {
  return api.delete<ThreadMessageResponse>(`/api/threads/${id}/unbookmark`, token);
}

export function repostThread(id: number | string, token: string): Promise<ThreadMessageResponse> {
  return api.post<ThreadMessageResponse>(`/api/threads/${id}/repost`, undefined, token);
}

export function unrepostThread(id: number | string, token: string): Promise<ThreadMessageResponse> {
  return api.delete<ThreadMessageResponse>(`/api/threads/${id}/unrepost`, token);
}

export function pinThread(id: number, on: boolean, token: string): Promise<ThreadMessageResponse> {
  return on ? api.post(`/api/threads/${id}/pin`, undefined, token) : api.delete(`/api/threads/${id}/unpin`, token);
}

export function archiveThread(id: number, on: boolean, token: string): Promise<void> {
  const path = `/api/threads/${id}/archive`;
  return on ? api.post(path, undefined, token) : api.delete(path, token);
}

export function getArchive(q: string, params: CursorParams, token: string): Promise<ThreadListResponse> {
  return api.get(`/api/threads/archive${cursorQuery(params, { q })}`, token);
}

/** How many posts would leave now if posts older than this were archived. */
export function countOldPosts(days: number, token: string): Promise<{ count: number }> {
  return api.get(`/api/threads/archive/old?days=${days}`, token);
}

/** Archives posts by themselves from this age, beginning now. 0 turns it off. */
export function setArchiveAfter(days: number, token: string): Promise<void> {
  return api.put('/api/threads/archive/after', { days }, token);
}

export function getLikes(params: CursorParams = {}, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/likes${cursorQuery(params)}`, token);
}

export function getBookmarks(params: CursorParams = {}, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/bookmarks${cursorQuery(params)}`, token);
}

export interface MentionUser {
  user_id: string;
  username: string;
  name: string;
  user_profile: string;
  is_following: boolean;
}

export async function searchMentions(q: string, token: string): Promise<MentionUser[]> {
  const raw = await api.get<{ data: MentionUser[] | null }>(
    `/api/threads/mention?q=${encodeURIComponent(q)}`,
    token
  );
  return raw.data ?? [];
}

export function markSeen(posts: SeenPost[], token: string, keepalive?: boolean): Promise<void> {
  return api.post<void>('/api/threads/seen', { posts }, token, keepalive);
}

export function hideThread(id: number, token: string): Promise<void> {
  return api.post<void>(`/api/threads/${id}/hide`, undefined, token);
}

export function unhideThread(id: number, token: string): Promise<void> {
  return api.delete<void>(`/api/threads/${id}/hide`, token);
}
