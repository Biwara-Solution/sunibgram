import { api } from '#lib/platform/api/api.ts';

export interface FollowMessageResponse {
  message: string;
}

/** A private account answers first, so the follow is only a request. */
export interface FollowResponse extends FollowMessageResponse {
  requested: boolean;
}

export function followUser(userId: number | string, token: string): Promise<FollowResponse> {
  return api.post<FollowResponse>(`/api/users/${userId}/follow`, undefined, token);
}

export function unfollowUser(userId: number | string, token: string): Promise<FollowMessageResponse> {
  return api.delete<FollowMessageResponse>(`/api/users/${userId}/unfollow`, token);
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
