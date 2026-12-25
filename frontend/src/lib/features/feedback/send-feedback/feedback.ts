import { api } from '#lib/platform/api/api.ts';

export type FeedbackType = 'bug' | 'feature_request';

export const FEEDBACK_MAX = 5000;

export function sendFeedback(type: FeedbackType, body: string, files: File[], token: string, key?: string): Promise<void> {
  const form = new FormData();
  form.append('type', type);
  form.append('body', body);
  files.forEach((file) => form.append('files', file));
  return api.post<void>('/api/feedback', form, token, false, key);
}
