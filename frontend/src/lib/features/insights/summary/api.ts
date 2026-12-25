import type { Insights } from '#lib/features/insights/insights.ts';
import { api } from '#lib/platform/api/api.ts';

export function getInsights(days: number, token: string): Promise<Insights> {
  return api.get<Insights>(`/api/insights?days=${days}`, token);
}
