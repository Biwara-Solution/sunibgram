import type { Person } from '#lib/features/people/person.ts';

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

export const PATH = '/api/feeds';
