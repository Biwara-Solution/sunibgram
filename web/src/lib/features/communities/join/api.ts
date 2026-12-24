import { url } from '#lib/features/communities/community.ts';
import { api } from '#lib/platform/api/api.ts';

export function joinCommunity(id: number, token: string): Promise<unknown> {
  return api.post(url(id, '/join'), undefined, token);
}

export function leaveCommunity(id: number, token: string): Promise<unknown> {
  return api.delete(url(id, '/leave'), token);
}

export function requestToJoinCommunity(id: number, token: string): Promise<unknown> {
  return api.post(url(id, '/requests'), undefined, token);
}

export function cancelCommunityJoinRequest(id: number, token: string): Promise<unknown> {
  return api.delete(url(id, '/requests'), token);
}
