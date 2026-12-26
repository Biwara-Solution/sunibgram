import type { EventFields, EventItem } from '#lib/features/events/event.ts';
import { api } from '#lib/platform/api/api.ts';

/** Creates an event, or changes the one with this id. */
export function saveEvent(id: string | undefined, fields: EventFields, token: string, key?: string): Promise<EventItem> {
  const form = new FormData();
  form.set('title', fields.title);
  form.set('description', fields.description);
  form.set('location', fields.location);
  form.set('type', fields.type);
  form.set('start_time', fields.start);
  form.set('end_time', fields.end);
  fields.campuses.forEach((campus) => form.append('faculty_location_ids', String(campus)));
  if (fields.banner) form.set('banner', fields.banner);
  if (fields.clearBanner) form.set('clear_banner', 'true');
  if (fields.document) form.set('document', fields.document);
  return id ? api.put(`/api/events/${id}`, form, token) : api.post('/api/events', form, token, false, key);
}
