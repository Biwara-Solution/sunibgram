import { url } from '#lib/features/communities/community.ts';
import { api } from '#lib/platform/api/api.ts';

export function pinCommunityPost(id: number, postId: number, on: boolean, token: string): Promise<unknown> {
  return on
    ? api.post(url(id, `/threads/${postId}/pin`), undefined, token)
    : api.delete(url(id, `/threads/${postId}/unpin`), token);
}

export function removeCommunityPost(id: number, postId: number, token: string): Promise<unknown> {
  return api.delete(url(id, `/threads/${postId}`), token);
}
