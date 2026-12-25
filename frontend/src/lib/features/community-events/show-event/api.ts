import type { CommunityEvent } from '#lib/features/community-events/event.ts';
import { api } from '#lib/platform/api/api.ts';

export function getCommunityEvent(id: number, token: string): Promise<CommunityEvent> {
  return api.get(`/api/community-events/${id}`, token);
}
