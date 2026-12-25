import { api } from '#lib/platform/api/api.ts';

/** The same emoji again takes the reaction back. */
export function reactToCommunityEvent(id: number, emoji: string, token: string): Promise<unknown> {
  return api.put(`/api/community-events/${id}/reaction`, { emoji }, token);
}
