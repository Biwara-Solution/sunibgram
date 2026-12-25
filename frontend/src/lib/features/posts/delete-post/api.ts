import type { ThreadMessageResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';

export function deleteThread(id: number | string, token: string): Promise<ThreadMessageResponse> {
  return api.delete<ThreadMessageResponse>(`/api/threads/${id}`, token);
}
