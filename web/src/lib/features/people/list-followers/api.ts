import type { FollowListParams, FollowListResponse } from '#lib/features/people/person.ts';
import { api } from '#lib/platform/api/api.ts';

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
