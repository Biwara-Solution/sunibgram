import { api } from '#lib/platform/api/api.ts';

/** Counts that the reader opened the author's profile from a post, or followed them from it. */
export function visitFromPost(id: number, followed: boolean, token: string): Promise<void> {
  return api.post<void>(`/api/threads/${id}/visit${followed ? '?followed=true' : ''}`, undefined, token);
}
