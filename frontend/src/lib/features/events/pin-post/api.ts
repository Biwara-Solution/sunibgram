import { api } from '#lib/platform/api/api.ts';

export function pinEventPost(id: string, postId: number, on: boolean, token: string): Promise<unknown> {
  return on
    ? api.post(`/api/events/${id}/threads/${postId}/pin`, undefined, token)
    : api.delete(`/api/events/${id}/threads/${postId}/unpin`, token);
}
