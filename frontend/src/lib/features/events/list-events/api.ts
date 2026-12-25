import type { EventFilters, EventItem } from '#lib/features/events/event.ts';
import type { ListPage } from '#lib/platform/lists/cursor.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export function findEvents(filters: EventFilters, params: CursorParams, token: string): Promise<ListPage<EventItem>> {
  return api.get(`/api/events${cursorQuery(params, { ...filters })}`, token);
}
