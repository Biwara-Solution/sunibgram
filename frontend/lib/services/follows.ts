import { api } from '../api';

export interface FollowMessageResponse {
  message: string;
}

/** A private account answers first, so the follow is only a request. */
export interface FollowResponse extends FollowMessageResponse {
  requested: boolean;
}

export interface FollowUser {
  user_id: number;
  name?: string;
  username: string;
  avatar_url?: string | null;
  faculty_name?: string;
  is_following: boolean;
  follows_you: boolean;
}

export interface FollowListResponse {
  data: FollowUser[];
  meta: { total: number; page: number; limit: number };
}

export interface FollowListParams {
  page?: number;
  limit?: number;
}

function query(params?: FollowListParams): string {
  const search = new URLSearchParams();

  if (params?.page !== undefined) {
    search.set('page', String(params.page));
  }

  if (params?.limit !== undefined) {
    search.set('limit', String(params.limit));
  }

  const value = search.toString();
  return value ? `?${value}` : '';
}

export function getFollowers(
  userId: number | string,
  token: string,
  params?: FollowListParams
): Promise<FollowListResponse> {
  return api.get<FollowListResponse>(`/api/follows/${userId}/followers${query(params)}`, token);
}

export function getFollowing(
  userId: number | string,
  token: string,
  params?: FollowListParams
): Promise<FollowListResponse> {
  return api.get<FollowListResponse>(`/api/follows/${userId}/following${query(params)}`, token);
}

export function followUser(userId: number | string, token: string): Promise<FollowResponse> {
  return api.post<FollowResponse>(`/api/users/${userId}/follow`, undefined, token);
}

export function unfollowUser(userId: number | string, token: string): Promise<FollowMessageResponse> {
  return api.delete<FollowMessageResponse>(`/api/users/${userId}/unfollow`, token);
}

/** People who asked to follow the reader. */
export function getFollowRequests(token: string, params?: FollowListParams): Promise<FollowListResponse> {
  return api.get<FollowListResponse>(`/api/follows/me/requests${query(params)}`, token);
}

export function answerFollowRequest(userId: number, accept: boolean, token: string): Promise<FollowMessageResponse> {
  const path = `/api/follows/me/requests/${userId}`;
  return accept
    ? api.post<FollowMessageResponse>(path, undefined, token)
    : api.delete<FollowMessageResponse>(path, token);
}

/** The private accounts that still have to answer the reader. */
export async function getRequestedIds(token: string): Promise<number[]> {
  const { user_ids } = await api.get<{ user_ids: number[] | null }>('/api/follows/me/requested', token);
  return user_ids ?? [];
}
