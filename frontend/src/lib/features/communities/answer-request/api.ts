import { url, type JoinRequest } from '#lib/features/communities/community.ts';
import { api } from '#lib/platform/api/api.ts';

export function getCommunityJoinRequests(id: number, token: string): Promise<{ data: JoinRequest[] }> {
  return api.get(url(id, '/requests'), token);
}

export function answerCommunityJoinRequest(id: number, userId: number, accept: boolean, token: string): Promise<unknown> {
  return api.post(url(id, `/requests/${userId}/${accept ? 'approve' : 'decline'}`), undefined, token);
}
