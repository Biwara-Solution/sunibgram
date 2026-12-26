import { PATH, type CollectionList } from '#lib/features/collections/collection.ts';
import type { ThreadListResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

export const getCollections = (token: string, postId?: number) =>
  api.get<CollectionList>(`${PATH}${postId ? `?post_id=${postId}` : ''}`, token);

export const getCollectionPosts = (id: number, params: CursorParams, token: string) =>
  api.get<ThreadListResponse>(`${PATH}/${id}/threads${cursorQuery(params)}`, token);
