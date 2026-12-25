import { getPage, type ListView } from '#lib/features/admin/lists.ts';
import { api } from '#lib/platform/api/api.ts';

export interface AdminUser {
  user_id: number;
  name: string;
  username: string;
  email: string;
  role_name: string;
  avatar_url?: string;
  faculty?: { faculty_name: string } | null;
  created_at: string;
  /** Set when an admin closed the account. */
  closed_at?: string;
  closed_reason?: string;
}

export interface AdminUserDetail extends AdminUser {
  follower_count: number;
  post_count: number;
  report_count: number;
}

export const getUsers = (view: ListView, token: string) =>
  getPage<AdminUser>('/api/admin/users', view, token, { q: 'q', filter: 'role' });

export const getUser = (id: number, token: string): Promise<AdminUserDetail> => api.get(`/api/admin/users/${id}`, token);

export const closeAccount = (id: number, reason: string, token: string): Promise<unknown> =>
  api.post(`/api/admin/users/${id}/close`, { reason }, token);

export const reopenAccount = (id: number, token: string): Promise<unknown> => api.post(`/api/admin/users/${id}/reopen`, {}, token);
