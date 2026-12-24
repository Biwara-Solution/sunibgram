import type { FollowUser } from '#lib/features/people/person.ts';
import type { ThreadListResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';
import { cursorQuery, type CursorParams } from '#lib/platform/lists/cursor.ts';

/** Someone who liked or reposted a post. */
export interface Reaction extends FollowUser {
  liked: boolean;
  reposted: boolean;
}

/** `quotes` is only on the first page. */
export interface ReactionPage {
  data: Reaction[];
  meta: { next_cursor?: string; quotes?: number };
}

/** Returns the new post, or only its id when the server could not read it back yet. */
export function getReactions(id: number, kind: string, params: CursorParams, token: string): Promise<ReactionPage> {
  return api.get<ReactionPage>(`/api/threads/${id}/reactions${cursorQuery(params, { kind })}`, token);
}

export function getQuotes(id: number, params: CursorParams, token: string): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/threads/${id}/quotes${cursorQuery(params)}`, token);
}
