import type { MessageResponse } from '#lib/features/auth/account.ts';
import { api } from '#lib/platform/api/api.ts';

/** The cookie says which session ends, so this works with an old access token too. */
export function logout(): Promise<MessageResponse> {
  return api.post<MessageResponse>('/api/auth/logout');
}
