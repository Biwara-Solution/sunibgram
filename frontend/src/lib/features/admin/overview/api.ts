import { api } from '#lib/platform/api/api.ts';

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
