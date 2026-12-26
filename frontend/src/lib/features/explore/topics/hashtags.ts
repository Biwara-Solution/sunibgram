import { api } from '#lib/platform/api/api.ts';

export interface Topic {
  name: string;
  posts: number;
  /** Set when more than half of the posts come from it. */
  faculty: string;
}

export interface Topics {
  /** 1 for today, 7 when the day was quiet. */
  days: number;
  data: Topic[];
}

export function getTopics(token: string): Promise<Topics> {
  return api.get<Topics>('/api/hashtags/topics', token);
}
