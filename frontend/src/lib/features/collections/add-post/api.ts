import { PATH } from '#lib/features/collections/collection.ts';
import { api } from '#lib/platform/api/api.ts';

/** Saves the post as well when it was not saved yet. */
export const addToCollection = (id: number, postId: number, token: string) =>
  api.post<unknown>(`${PATH}/${id}/threads`, { thread_id: postId }, token);

export const removeFromCollection = (id: number, postId: number, token: string) =>
  api.delete<unknown>(`${PATH}/${id}/threads/${postId}`, token);
