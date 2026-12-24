import { PATH, type CollectionInput } from '#lib/features/collections/collection.ts';
import { api } from '#lib/platform/api/api.ts';

export const createCollection = (input: CollectionInput, token: string) =>
  api.post<{ collection_id: number }>(PATH, input, token);

export const updateCollection = (id: number, input: CollectionInput, token: string) =>
  api.patch<unknown>(`${PATH}/${id}`, input, token);

export const deleteCollection = (id: number, token: string) => api.delete<unknown>(`${PATH}/${id}`, token);
