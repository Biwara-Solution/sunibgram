import { url } from '#lib/features/communities/community.ts';
import { api } from '#lib/platform/api/api.ts';

/** Puts the community on top of the reader's own list, or takes it off. */
export function keepCommunityOnTop(id: number, on: boolean, token: string): Promise<unknown> {
  return on ? api.post(url(id, '/pin'), undefined, token) : api.delete(url(id, '/unpin'), token);
}
