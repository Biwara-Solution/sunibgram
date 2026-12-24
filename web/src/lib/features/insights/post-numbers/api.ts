import type { PostInsights } from '#lib/features/insights/insights.ts';
import { api } from '#lib/platform/api/api.ts';

export function getPostInsights(id: number, token: string): Promise<PostInsights> {
  return api.get<PostInsights>(`/api/insights/posts/${id}`, token);
}
