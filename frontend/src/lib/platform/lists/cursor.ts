/** How to read a list of posts: start at the top, or continue where the last page ended. */
export interface CursorParams {
  cursor?: string;
  limit?: number;
}

export function cursorQuery(params: CursorParams = {}, extra: Record<string, string | undefined> = {}): string {
  const search = new URLSearchParams();
  for (const [name, value] of Object.entries(extra)) if (value) search.set(name, value);
  if (params.cursor) search.set('cursor', params.cursor);
  if (params.limit) search.set('limit', String(params.limit));
  const query = search.toString();
  return query ? `?${query}` : '';
}

/** One part of a list, and where the next one starts. */
export interface ListPage<T> {
  data: T[];
  meta: { next_cursor?: string };
}
