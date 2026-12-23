import { api } from '../api';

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
}

export interface FeedItemResponse {
  type: string;
  parent_context?: FeedParentContext;
  id: number;
  parent_id: number | null;
  root_id: number | null;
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
  is_liked?: boolean;
  is_bookmarked?: boolean;
  is_reposted?: boolean;
  is_pin?: boolean;
  pinned_by_admin?: boolean;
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
  keepMediaIds?: number[];
  isPrivate?: boolean;
  poll?: ThreadPollInput;
  replyPermission?: string;
  eventId?: string;
}

export function cursorQuery(params: CursorParams = {}, extra: Record<string, string> = {}): string {
  const search = new URLSearchParams(extra);
  if (params.cursor) search.set('cursor', params.cursor);
  if (params.limit) search.set('limit', String(params.limit));
  const value = search.toString();
  return value ? `?${value}` : '';
}

function buildThreadFormData(params: ThreadMutationParams): FormData {
  const formData = new FormData();
  formData.append('content', params.content);
  if (params.parentId !== undefined) {
    formData.append('parent_id', String(params.parentId));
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

export function getThread(id: number | string, token: string): Promise<ThreadResponse> {
  return api.get<ThreadResponse>(`/api/threads/${id}`, token);
}

export function getThreadFeed(id: number | string, token: string): Promise<FeedItemResponse> {
  return api.get<FeedItemResponse>(`/api/threads/${id}`, token);
}

export function getThreadChain(
  id: number | string,
  params: CursorParams = {},
  token: string
): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/${id}/chain${cursorQuery(params)}`, token);
}

export function createThread(params: ThreadMutationParams, token: string): Promise<ThreadResponse> {
  return api.post<ThreadResponse>('/api/threads', buildThreadFormData(params), token);
}

export interface EventThreadParams {
  content: string;
  files?: File[];
  eventId: string;
  isOfficial: boolean;
  parentId?: number | string;
}

export function createEventThread(params: EventThreadParams, token: string): Promise<{ message: string }> {
  const formData = new FormData();
  formData.append('content', params.content);
  formData.append('event_id', params.eventId);
  formData.append('is_official', params.isOfficial ? 'true' : 'false');
  if (params.parentId !== undefined) formData.append('parent_id', String(params.parentId));
  params.files?.forEach((file) => formData.append('files', file));
  return api.post<{ message: string }>('/api/threads-event', formData, token);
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

export function pinThread(id: number | string, token: string): Promise<ThreadMessageResponse> {
  return api.post<ThreadMessageResponse>(`/api/threads/${id}/pin`, undefined, token);
}

export function getLikes(token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>('/api/likes', token);
}

export function getBookmarks(token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>('/api/bookmarks', token);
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
