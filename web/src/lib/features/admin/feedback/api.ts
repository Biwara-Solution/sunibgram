import { getPage, type ListView } from '#lib/features/admin/lists.ts';
import { api } from '#lib/platform/api/api.ts';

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
