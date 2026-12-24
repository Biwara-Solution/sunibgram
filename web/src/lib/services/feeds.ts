import { api } from '../api.ts';
import type { Person } from './follows.ts';
import { cursorQuery, type CursorParams, type ThreadListResponse } from './threads.ts';

export interface Feed {
  id: number;
  owner_id: number;
  owner_name: string;
  name: string;
  topics: string[];
  is_public: boolean;
  /** Someone else's feed that the reader added. */
  added: boolean;
}

export interface OpenFeed extends Feed {
  people_count: number;
  /** Only the owner gets the names. */
  people?: Person[];
}

export interface FeedList {
  data: Feed[];
  /** `following`, `faculty` and feed ids. What is missing comes last. */
  order: string[];
}

export interface FeedInput {
  name: string;
  topics: string[];
  people: number[];
  is_public: boolean;
}

export const MAX_FEED_NAME = 40;
export const MAX_TOPICS = 5;
export const MIN_TOPIC = 2;
export const MAX_TOPIC = 40;

const PATH = '/api/feeds';

export const getFeeds = (token: string) => api.get<FeedList>(PATH, token);

export const getFeed = (id: number, token: string) => api.get<OpenFeed>(`${PATH}/${id}`, token);

export const getFeedPosts = (id: number, params: CursorParams, token: string) =>
  api.get<ThreadListResponse>(`${PATH}/${id}/threads${cursorQuery(params)}`, token);

/** Without an id it makes a new feed. */
export const saveFeed = (id: number | undefined, input: FeedInput, token: string) =>
  id ? api.put<{ id: number }>(`${PATH}/${id}`, input, token) : api.post<{ id: number }>(PATH, input, token);

export const deleteFeed = (id: number, token: string) => api.delete<unknown>(`${PATH}/${id}`, token);

export const addFeed = (id: number, on: boolean, token: string) =>
  on ? api.post<unknown>(`${PATH}/${id}/add`, undefined, token) : api.delete<unknown>(`${PATH}/${id}/add`, token);

export const saveFeedOrder = (order: string[], token: string) => api.put<unknown>(`${PATH}/order`, { order }, token);
