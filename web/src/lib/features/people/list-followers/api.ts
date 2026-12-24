import type { FollowUser } from '#lib/features/people/person.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams, type ListPage } from '#lib/platform/lists/cursor.ts';

export type PeopleKind = 'followers' | 'following';

export const getPeopleOf = (userId: number, kind: PeopleKind, params: CursorParams, token: string) =>
  api.get<ListPage<FollowUser>>(`/api/follows/${userId}/${kind}${cursorQuery(params)}`, token);
