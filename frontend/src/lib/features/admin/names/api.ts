import { api } from '#lib/platform/api/api.ts';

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
  id === undefined ? api.post(path, body(fields), token) : api.put(`${path}/${id}`, body(fields), token);

const removeFrom = (path: string): NamedList['remove'] => (id, token) => api.delete(`${path}/${id}`, token);

export const ROLES: NamedList = {
  get: async (token) =>
    (await api.get<{ role_id: number; name: string }[]>('/api/admin/roles', token)).map((r) => ({ id: r.role_id, name: r.name })),
  save: saveTo('/api/admin/roles', ({ name }) => ({ name })),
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
