import { api } from '../api';
import { cursorQuery, type CursorParams, type ThreadListResponse } from './threads';

interface RawExplorePerson {
  userId: number;
  user_profile_pic: string;
  username: string;
  name: string;
  bio?: string;
  is_following: boolean;
  follows_you?: boolean;
  faculty?: string;
  mutual_count?: number;
}

export interface ExplorePerson {
  userId: number;
  userProfilePic: string;
  username: string;
  name: string;
  bio?: string;
  isFollowing: boolean;
  followsYou: boolean;
  faculty: string;
  /** How many people the viewer follows who follow this person. */
  mutualCount: number;
}

export interface FoundCommunity {
  community_id: number;
  community_name: string;
  description: string;
  category: string;
  is_private: boolean;
  is_join: boolean;
  is_requested: boolean;
  /** The reader keeps it on top of their own list. */
  is_pinned: boolean;
  banner_url: string;
}

export interface CommunityFilters {
  q?: string;
  /** Category id. */
  category?: string;
  membership?: 'joined' | 'not_joined';
}

/** One page of a list. It has no next_cursor on the last page. */
export interface FoundPage<T> {
  data: T[];
  meta: { next_cursor?: string };
}

export interface PostFilters {
  /** Faculty id. */
  faculty?: string;
  days?: string;
  /** Username. */
  from?: string;
}

function mapPerson(raw: RawExplorePerson): ExplorePerson {
  return {
    userId: raw.userId,
    userProfilePic: raw.user_profile_pic,
    username: raw.username,
    name: raw.name,
    bio: raw.bio ?? '',
    isFollowing: raw.is_following,
    followsYou: raw.follows_you ?? false,
    faculty: raw.faculty ?? '',
    mutualCount: raw.mutual_count ?? 0,
  };
}

export function searchPosts(
  sort: 'top' | 'latest',
  q: string,
  filters: PostFilters,
  params: CursorParams,
  token: string,
): Promise<ThreadListResponse> {
  return api.get<ThreadListResponse>(`/api/explore/${sort}${cursorQuery(params, { q, ...filters })}`, token);
}

export async function searchPeople(q: string, params: CursorParams, token: string): Promise<FoundPage<ExplorePerson>> {
  const raw = await api.get<FoundPage<RawExplorePerson>>(`/api/explore/people${cursorQuery(params, { q })}`, token);
  return { ...raw, data: raw.data.map(mapPerson) };
}

export async function getPeople(q: string, token: string): Promise<ExplorePerson[]> {
  return (await searchPeople(q, {}, token)).data;
}

export function findCommunities(filters: CommunityFilters, params: CursorParams, token: string): Promise<FoundPage<FoundCommunity>> {
  return api.get<FoundPage<FoundCommunity>>(`/api/explore/communities${cursorQuery(params, { ...filters })}`, token);
}

export async function getSuggestedPeople(token: string, limit = 10): Promise<ExplorePerson[]> {
  const raw = await api.get<{ data: RawExplorePerson[] }>(
    `/api/users/suggested?limit=${limit}`,
    token
  );
  return raw.data.map(mapPerson);
}

// Onboarding follow gate. Empty q → ranked suggestions; q → people search.
// Either way ≤10, self- and admin-excluded (server-enforced).
export async function getOnboardingPeople(token: string, q = '', limit = 10): Promise<ExplorePerson[]> {
  const raw = await api.get<{ data: RawExplorePerson[] }>(
    `/api/users/onboarding/suggestions?q=${encodeURIComponent(q)}&limit=${limit}`,
    token
  );
  return (raw.data ?? []).map(mapPerson);
}

export async function getSuggestedPeoplePreview(token: string): Promise<ExplorePerson[]> {
  const raw = await api.get<{ data: RawExplorePerson[] }>('/api/users/suggested/preview', token);
  return (raw.data ?? []).map(mapPerson);
}

export async function getMutualSuggestions(token: string, page: number, limit = 10): Promise<ExplorePerson[]> {
  const raw = await api.get<{ data: RawExplorePerson[] }>(
    `/api/users/suggestions/mutual?page=${page}&limit=${limit}`,
    token
  );
  return (raw.data ?? []).map(mapPerson);
}

export async function getFacultySuggestions(token: string, page: number, limit = 10): Promise<ExplorePerson[]> {
  const raw = await api.get<{ data: RawExplorePerson[] }>(
    `/api/users/suggestions/faculty?page=${page}&limit=${limit}`,
    token
  );
  return (raw.data ?? []).map(mapPerson);
}
