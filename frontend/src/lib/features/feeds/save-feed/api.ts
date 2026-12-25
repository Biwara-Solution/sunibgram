import { PATH, type FeedInput } from '#lib/features/feeds/feed.ts';
import { api } from '#lib/platform/api/api.ts';

/** Without an id it makes a new feed. */
export const saveFeed = (id: number | undefined, input: FeedInput, token: string) =>
  id ? api.put<{ id: number }>(`${PATH}/${id}`, input, token) : api.post<{ id: number }>(PATH, input, token);

export const deleteFeed = (id: number, token: string) => api.delete<unknown>(`${PATH}/${id}`, token);

export const addFeed = (id: number, on: boolean, token: string) =>
  on ? api.post<unknown>(`${PATH}/${id}/add`, undefined, token) : api.delete<unknown>(`${PATH}/${id}/add`, token);
