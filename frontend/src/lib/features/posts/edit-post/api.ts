import type { ThreadMessageResponse } from '#lib/features/posts/post.ts';
import { buildThreadFormData, type ThreadMutationParams } from '#lib/features/posts/postForm.ts';
import { api } from '#lib/platform/api/api.ts';

export function updateThread(
  id: number | string,
  params: ThreadMutationParams,
  token: string
): Promise<ThreadMessageResponse> {
  return api.put<ThreadMessageResponse>(`/api/threads/${id}`, buildThreadFormData(params), token);
}
