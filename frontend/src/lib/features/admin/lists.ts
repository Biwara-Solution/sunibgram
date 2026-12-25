import { api } from '#lib/platform/api/api.ts';

/** What a list shows now. The address of the page holds the same three values. */
export interface ListView {
  q: string;
  filter: string;
  page: number;
}

export interface AdminPage<T> {
  data: T[];
  meta: { total: number; page: number; limit: number };
}

export function getPage<T>(path: string, { q, filter, page }: ListView, token: string, names = { q: 'q', filter: 'status' }): Promise<AdminPage<T>> {
  const search = new URLSearchParams({ page: String(page), limit: '20' });
  if (q) search.set(names.q, q);
  if (filter) search.set(names.filter, filter);
  return api.get(`${path}?${search}`, token);
}
