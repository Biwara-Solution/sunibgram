import { getPage, type ListView } from '#lib/features/admin/lists.ts';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';

export type ReportStatus = 'pending' | 'resolved' | 'rejected';

export interface ReportPerson {
  user_id: number;
  username: string;
  avatar_url?: string;
}

export interface Report {
  id: string;
  about: 'person' | 'post' | 'reply';
  status: ReportStatus;
  type: string;
  /** The reported account or the author of the post. Missing when the account is gone. */
  person?: ReportPerson;
  /** Missing when the post is gone. */
  post_id?: number;
  text: string;
  has_media: boolean;
  reporter: ReportPerson;
  explanation: string;
  created_at: string;
  closed_by?: string;
  closed_at?: string;
}

export interface ReportDetail extends Report {
  post?: ThreadItem;
  other_reports: number;
  same_post: number;
}

export const getReports = (view: ListView, token: string) => getPage<Report>('/api/reports', view, token);

export const getReport = (id: string, token: string): Promise<ReportDetail> => api.get(`/api/reports/${id}`, token);

export const setReportStatus = (id: string, status: ReportStatus, token: string): Promise<unknown> =>
  api.put(`/api/reports/${id}/status`, { status }, token);

export const removeReportedPost = (id: string, token: string): Promise<unknown> => api.delete(`/api/reports/${id}/post`, token);
