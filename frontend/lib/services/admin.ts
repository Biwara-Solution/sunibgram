import { api } from '../api';
import type { EventItem, EventDetail } from './events';
import type { ThreadItem } from './threads';

/** What a list shows now. The address of the page holds the same three values. */
export interface ListView {
  q: string;
  filter: string;
  page: number;
}

export interface AdminPage<T> {
  data: T[];
  meta: { total: number; page: number; limit: number };
}

function getPage<T>(path: string, { q, filter, page }: ListView, token: string, names = { q: 'q', filter: 'status' }): Promise<AdminPage<T>> {
  const search = new URLSearchParams({ page: String(page), limit: '20' });
  if (q) search.set(names.q, q);
  if (filter) search.set(names.filter, filter);
  return api.get(`${path}?${search}`, token);
}

export interface Overview {
  open_reports: number;
  pending_events: number;
  open_feedback: number;
  accounts: number;
  communities: number;
  upcoming_events: number;
}

export const getOverview = (token: string): Promise<Overview> => api.get('/api/admin/overview', token);
export const clearCopies = (token: string): Promise<unknown> => api.post('/api/admin/cache/clear', {}, token);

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
  getPage<AdminUser>('/api/admin/users/', view, token, { q: 'q', filter: 'role' });
export const getUser = (id: number, token: string): Promise<AdminUserDetail> => api.get(`/api/admin/users/${id}`, token);

export const closeAccount = (id: number, reason: string, token: string): Promise<unknown> =>
  api.post(`/api/admin/users/${id}/close`, { reason }, token);
export const reopenAccount = (id: number, token: string): Promise<unknown> => api.post(`/api/admin/users/${id}/reopen`, {}, token);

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

export type FeedbackStatus = 'open' | 'planned' | 'in_progress' | 'resolved' | 'rejected';

export interface Feedback {
  id: string;
  type: 'bug' | 'feature_request';
  body: string;
  status: FeedbackStatus;
  images: string[] | null;
  author: { user_id: number; username: string };
  created_at: string;
}

export const getFeedback = (view: ListView, token: string) => getPage<Feedback>('/api/feedback', view, token);
export const setFeedbackStatus = (id: string, status: FeedbackStatus, token: string): Promise<unknown> =>
  api.patch(`/api/feedback/${id}/status`, { status }, token);

export interface EventToReview extends EventDetail {
  /** Changes with every edit. An approval counts only for the version that was read. */
  version: number;
  /** Earlier answers of admins, newest last. */
  notes?: { revision_number: number; notes: string; admin_name: string; created_at: string }[];
}

export const getEvents = (view: ListView, token: string) =>
  getPage<EventItem>('/api/events/admin', view, token, { q: 'name', filter: 'status' });
export const getEventToReview = (id: string, token: string): Promise<EventToReview> => api.get(`/api/events/${id}`, token);

export type EventAnswer = 'approve' | 'decline' | 'revision';

export const answerEvent = ({ id, version }: EventToReview, answer: EventAnswer, note: string, token: string): Promise<unknown> =>
  api.patch(`/api/events/${id}/${answer}`, answer === 'approve' ? { version } : answer === 'decline' ? { reason: note } : { note }, token);

/** One row of the short lists: roles, faculties, categories and report types. */
export interface NamedItem {
  id: string | number;
  name: string;
  /** Only report types have it. */
  text?: string;
  /** How many students or communities use it. */
  count?: number;
}

export interface NamedFields {
  name: string;
  text: string;
}

/** A short list: read it, add to it, rename and delete in it. */
export interface NamedList {
  get: (token: string) => Promise<NamedItem[]>;
  /** Adds an item, or changes the one with this id. */
  save: (id: NamedItem['id'] | undefined, fields: NamedFields, token: string) => Promise<unknown>;
  remove: (id: NamedItem['id'], token: string) => Promise<unknown>;
}

const saveTo = (path: string, body: (fields: NamedFields) => unknown): NamedList['save'] => (id, fields, token) =>
  id === undefined ? api.post(path, body(fields), token) : api.put(`${path.replace(/\/$/, '')}/${id}`, body(fields), token);
const removeFrom = (path: string): NamedList['remove'] => (id, token) => api.delete(`${path}/${id}`, token);

export const ROLES: NamedList = {
  get: async (token) =>
    (await api.get<{ role_id: number; name: string }[]>('/api/admin/roles/', token)).map((r) => ({ id: r.role_id, name: r.name })),
  save: saveTo('/api/admin/roles/', ({ name }) => ({ name })),
  remove: removeFrom('/api/admin/roles'),
};

export const FACULTIES: NamedList = {
  get: async (token) => {
    const { data } = await api.get<{ data: { faculty_id: number; faculty_name: string; student_count: number }[] }>('/api/admin/faculties', token);
    return data.map((f) => ({ id: f.faculty_id, name: f.faculty_name, count: f.student_count }));
  },
  save: saveTo('/api/faculties', ({ name }) => ({ faculty_name: name })),
  remove: removeFrom('/api/faculties'),
};

export const CATEGORIES: NamedList = {
  get: async (token) => {
    const { data } = await api.get<{ data: { id: string; name: string; community_count: number }[] }>('/api/admin/categories', token);
    return data.map((c) => ({ id: c.id, name: c.name, count: c.community_count }));
  },
  save: saveTo('/api/categories', ({ name }) => ({ name })),
  remove: removeFrom('/api/categories'),
};

export const REPORT_TYPES: NamedList = {
  get: async (token) => {
    const { data } = await api.get<{ data: { id: string; name: string; description: string }[] }>('/api/violations', token);
    return data.map((v) => ({ id: v.id, name: v.name, text: v.description }));
  },
  save: saveTo('/api/violations', ({ name, text }) => ({ name, description: text })),
  remove: removeFrom('/api/violations'),
};

export interface SchemaColumn {
  name: string;
  type: string;
  nullable: boolean;
  is_pk: boolean;
  is_unique: boolean;
  is_fk: boolean;
  fk_table?: string;
  fk_column?: string;
}

export interface SchemaTable {
  name: string;
  about: string;
  columns: SchemaColumn[];
  referenced_by: { from_table: string; from_column: string; to_column: string }[];
}

export const getTables = async (token: string): Promise<SchemaTable[]> =>
  (await api.get<{ tables: SchemaTable[] }>('/api/admin/schema/', token)).tables;

export interface TrendReason {
  code: string;
  label: string;
  count: number;
}

export const getTrendReasons = async (token: string): Promise<TrendReason[]> =>
  (await api.get<{ data: TrendReason[] }>('/api/trend-reports/stats', token)).data;
