import { api } from '../api.ts';
import { cursorQuery, type CursorParams, type ThreadListResponse } from './threads.ts';

export interface Collection {
  id: number;
  name: string;
  description?: string | null;
  item_count: number;
  /** For the post that the list was asked about. */
  has_post: boolean;
}

export interface CollectionList {
  data: Collection[];
  /** Every saved post, in a collection or not. */
  saved_count: number;
}

export interface CollectionInput {
  name: string;
  description?: string;
}

export const MAX_COLLECTIONS = 50;
export const MAX_COLLECTION_NAME = 50;

const PATH = '/api/bookmark-collections';

export const getCollections = (token: string, postId?: number) =>
  api.get<CollectionList>(`${PATH}${postId ? `?post_id=${postId}` : ''}`, token);

export const createCollection = (input: CollectionInput, token: string) =>
  api.post<{ collection_id: number }>(PATH, input, token);

export const updateCollection = (id: number, input: CollectionInput, token: string) =>
  api.patch<unknown>(`${PATH}/${id}`, input, token);

export const deleteCollection = (id: number, token: string) => api.delete<unknown>(`${PATH}/${id}`, token);

export const getCollectionPosts = (id: number, params: CursorParams, token: string) =>
  api.get<ThreadListResponse>(`${PATH}/${id}/threads${cursorQuery(params)}`, token);

/** Saves the post as well when it was not saved yet. */
export const addToCollection = (id: number, postId: number, token: string) =>
  api.post<unknown>(`${PATH}/${id}/threads`, { thread_id: postId }, token);

export const removeFromCollection = (id: number, postId: number, token: string) =>
  api.delete<unknown>(`${PATH}/${id}/threads/${postId}`, token);
