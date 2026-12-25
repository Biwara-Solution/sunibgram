import {
  mapPerson,
  type ExplorePerson,
  type RawExplorePerson,
  type FoundCommunity,
} from '#lib/features/explore/found.ts';
import type { ThreadListResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams, type ListPage } from '#lib/platform/lists/cursor.ts';

export interface CommunityFilters {
  q?: string;
  /** Category id. */
  category?: string;
  membership?: 'joined' | 'not_joined';
}

export interface PostFilters {
  /** Faculty id. */
  faculty?: string;
  days?: string;
  /** Username. */
  from?: string;
}

export function searchPosts(
  sort: 'top' | 'latest',
  q: string,
  filters: PostFilters,
  params: CursorParams,
  token: string,
): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/explore/${sort}${cursorQuery(params, { q, ...filters })}`, token);
}

export async function searchPeople(q: string, params: CursorParams, token: string): Promise<ListPage<ExplorePerson>> {
  const raw = await api.get<ListPage<RawExplorePerson>>(`/api/explore/people${cursorQuery(params, { q })}`, token);
  return { ...raw, data: raw.data.map(mapPerson) };
}

export function findCommunities(filters: CommunityFilters, params: CursorParams, token: string): Promise<ListPage<FoundCommunity>> {
  return api.get<ListPage<FoundCommunity>>(`/api/explore/communities${cursorQuery(params, { ...filters })}`, token);
}
