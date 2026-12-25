import type { ThreadItem } from '#lib/features/posts/post.ts';
import { buildThreadFormData, type ThreadMutationParams } from '#lib/features/posts/postForm.ts';
import { api } from '#lib/platform/api/api.ts';

export function createPost(
  { communityId, ...params }: ThreadMutationParams & { communityId?: number },
  token: string,
  key?: string
): Promise<ThreadItem | { id: number }> {
  const path = communityId ? `/api/communities/${communityId}/threads` : '/api/threads';
  return api.post(path, buildThreadFormData(params), token, false, key);
}
