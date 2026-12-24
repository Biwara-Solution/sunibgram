import type { ThreadMessageResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';

export function pinThread(id: number, on: boolean, token: string): Promise<ThreadMessageResponse> {
  return on ? api.post(`/api/threads/${id}/pin`, undefined, token) : api.delete(`/api/threads/${id}/unpin`, token);
}
