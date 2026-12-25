import { api } from '#lib/platform/api/api.ts';

export function deleteEvent(id: string, token: string): Promise<unknown> {
  return api.delete(`/api/events/${id}`, token);
}
