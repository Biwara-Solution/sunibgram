import type { ViewPlace } from '#lib/features/insights/insights.ts';
import { api } from '#lib/platform/api/api.ts';

export interface SeenPost {
  id: number;
  /** 0 means scrolled past. */
  seconds: number;
  from: ViewPlace;
}

export function markSeen(posts: SeenPost[], token: string, keepalive?: boolean): Promise<void> {
  return api.post<void>('/api/threads/seen', { posts }, token, keepalive);
}
