import { api } from '#lib/platform/api/api.ts';

/** Hides the account now and ends every session. Logging in before `delete_after` keeps it. */
export function deleteAccount(password: string, token: string): Promise<{ delete_after: string }> {
  return api.delete('/api/auth/account', token, { password });
}
