import { api } from '#lib/platform/api/api.ts';

export function joinEvent(id: string, on: boolean, token: string): Promise<unknown> {
  return on ? api.post(`/api/events/${id}/join`, undefined, token) : api.delete(`/api/events/${id}/leave`, token);
}
