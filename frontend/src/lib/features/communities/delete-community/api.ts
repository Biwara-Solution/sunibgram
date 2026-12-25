import { url } from '#lib/features/communities/community.ts';
import { api } from '#lib/platform/api/api.ts';

export function deleteCommunity(id: number, token: string): Promise<unknown> {
  return api.delete(url(id), token);
}
