import type { CommunityEventFields, CommunityEvent } from '#lib/features/community-events/event.ts';
import { api } from '#lib/platform/api/api.ts';

function toForm(fields: CommunityEventFields): FormData {
  const form = new FormData();
  form.set('title', fields.title);
  form.set('description', fields.description);
  form.set('location', fields.location);
  form.set('start_time', fields.start);
  form.set('end_time', fields.end);
  // An empty value says that nobody is invited. Without the field the server keeps the old list.
  (fields.invited.length ? fields.invited : ['']).forEach((id) => form.append('invitee_user_ids', String(id)));
  if (fields.banner) form.set('banner', fields.banner);
  if (fields.clearBanner) form.set('clear_banner', 'true');
  return form;
}

export function createCommunityEvent(communityId: number, fields: CommunityEventFields, token: string, key?: string): Promise<CommunityEvent> {
  return api.post(`/api/communities/${communityId}/community-events`, toForm(fields), token, false, key);
}

export function updateCommunityEvent(id: number, fields: CommunityEventFields, token: string): Promise<CommunityEvent> {
  return api.put(`/api/community-events/${id}`, toForm(fields), token);
}

export function deleteCommunityEvent(id: number, token: string): Promise<unknown> {
  return api.delete(`/api/community-events/${id}`, token);
}
