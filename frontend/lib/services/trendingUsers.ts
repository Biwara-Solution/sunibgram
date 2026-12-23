import { api } from '../api';

interface RawTrendingUser {
  userId: number;
  username: string;
  name: string;
  profile: string;
  is_following: boolean;
  score: number;
  detail: {
    received: {
      likes: number;
      comments: number;
      bookmarks: number;
      reposts: number;
      thread_count: number;
    };
    given: {
      likes: number;
      bookmarks: number;
      comments: number;
      posts: number;
    };
  };
}

interface RawTrendingUsersMeta {
  total: number;
  page: number;
  limit: number;
  cached_at: string;
  refresh_at: string;
  refresh_in_seconds: number;
}

interface RawTrendingUsersResponse {
  data: RawTrendingUser[];
  meta: RawTrendingUsersMeta;
}

export interface TrendingUserReceived {
  likes: number;
  comments: number;
  bookmarks: number;
  reposts: number;
  threadCount: number;
}

export interface TrendingUserGiven {
  likes: number;
  bookmarks: number;
  comments: number;
  posts: number;
}

export interface TrendingUser {
  userId: number;
  username: string;
  name: string;
  profile: string;
  isFollowing: boolean;
  score: number;
  received: TrendingUserReceived;
  given: TrendingUserGiven;
}

export interface TrendingUsersMeta {
  total: number;
  page: number;
  limit: number;
  cachedAt: string;
  refreshAt: string;
  refreshInSeconds: number;
}

export interface TrendingUsersResponse {
  data: TrendingUser[];
  meta: TrendingUsersMeta;
}

function mapTrendingUser(raw: RawTrendingUser): TrendingUser {
  return {
    userId: raw.userId,
    username: raw.username,
    name: raw.name,
    profile: raw.profile,
    isFollowing: raw.is_following,
    score: raw.score,
    received: {
      likes: raw.detail.received.likes,
      comments: raw.detail.received.comments,
      bookmarks: raw.detail.received.bookmarks,
      reposts: raw.detail.received.reposts,
      threadCount: raw.detail.received.thread_count,
    },
    given: {
      likes: raw.detail.given.likes,
      bookmarks: raw.detail.given.bookmarks,
      comments: raw.detail.given.comments,
      posts: raw.detail.given.posts,
    },
  };
}

export async function getTrendingUsers(
  token: string,
  page = 1,
  limit = 20,
): Promise<TrendingUsersResponse> {
  const raw = await api.get<RawTrendingUsersResponse>(
    `/api/trending-users?page=${page}&limit=${limit}`,
    token,
  );
  return {
    data: (raw.data ?? []).map(mapTrendingUser),
    meta: {
      total: raw.meta.total,
      page: raw.meta.page,
      limit: raw.meta.limit,
      cachedAt: raw.meta.cached_at,
      refreshAt: raw.meta.refresh_at,
      refreshInSeconds: raw.meta.refresh_in_seconds,
    },
  };
}

interface RawMyTrendingCurrent {
  userId: number;
  username: string;
  name: string;
  profile: string;
  rank: number | null;
  score: number;
  detail: RawTrendingUser['detail'];
  meta: RawTrendingUsersMeta;
}

export interface MyTrendingCurrent {
  userId: number;
  username: string;
  name: string;
  profile: string;
  rank: number | null;
  score: number;
  received: TrendingUserReceived;
  given: TrendingUserGiven;
  meta: TrendingUsersMeta;
}

export async function getMyTrendingCurrent(token: string): Promise<MyTrendingCurrent> {
  const raw = await api.get<RawMyTrendingCurrent>('/api/trending-users/my-current', token);
  return {
    userId: raw.userId,
    username: raw.username,
    name: raw.name,
    profile: raw.profile,
    rank: raw.rank,
    score: raw.score,
    received: {
      likes: raw.detail.received.likes,
      comments: raw.detail.received.comments,
      bookmarks: raw.detail.received.bookmarks,
      reposts: raw.detail.received.reposts,
      threadCount: raw.detail.received.thread_count,
    },
    given: {
      likes: raw.detail.given.likes,
      bookmarks: raw.detail.given.bookmarks,
      comments: raw.detail.given.comments,
      posts: raw.detail.given.posts,
    },
    meta: {
      total: raw.meta.total,
      page: raw.meta.page,
      limit: raw.meta.limit,
      cachedAt: raw.meta.cached_at,
      refreshAt: raw.meta.refresh_at,
      refreshInSeconds: raw.meta.refresh_in_seconds,
    },
  };
}

interface RawMyTrendingHistoryItem {
  snapshot_id: number;
  week_start: string;
  rank: number;
  score: number;
  detail: RawTrendingUser['detail'];
}

interface RawMyTrendingHistoryMonth {
  year: number;
  month: number;
}

interface RawMyTrendingHistoryMeta {
  start_date: string;
  end_date: string;
  available_months: RawMyTrendingHistoryMonth[];
}

interface RawMyTrendingHistoryResponse {
  data: RawMyTrendingHistoryItem[];
  meta: RawMyTrendingHistoryMeta;
}

export interface MyTrendingHistoryItem {
  snapshotId: number;
  weekStart: string;
  rank: number;
  score: number;
  received: TrendingUserReceived;
  given: TrendingUserGiven;
}

export interface MyTrendingHistoryMonth {
  year: number;
  month: number;
}

export interface MyTrendingHistoryResult {
  data: MyTrendingHistoryItem[];
  startDate: string;
  endDate: string;
  availableMonths: MyTrendingHistoryMonth[];
}

export async function getMyTrendingHistory(
  token: string,
  startDate?: string,
  endDate?: string,
): Promise<MyTrendingHistoryResult> {
  const qs = new URLSearchParams();
  if (startDate && endDate) {
    qs.set('start_date', startDate);
    qs.set('end_date', endDate);
  }
  const path = `/api/trending-users/my-history${qs.toString() ? `?${qs}` : ''}`;
  const raw = await api.get<RawMyTrendingHistoryResponse>(path, token);
  const items = (raw.data ?? []).map<MyTrendingHistoryItem>((r) => ({
    snapshotId: r.snapshot_id,
    weekStart: r.week_start,
    rank: r.rank,
    score: r.score,
    received: {
      likes: r.detail.received.likes,
      comments: r.detail.received.comments,
      bookmarks: r.detail.received.bookmarks,
      reposts: r.detail.received.reposts,
      threadCount: r.detail.received.thread_count,
    },
    given: {
      likes: r.detail.given.likes,
      bookmarks: r.detail.given.bookmarks,
      comments: r.detail.given.comments,
      posts: r.detail.given.posts,
    },
  }));
  return {
    data: items,
    startDate: raw.meta.start_date,
    endDate: raw.meta.end_date,
    availableMonths: (raw.meta.available_months ?? []).map((m) => ({
      year: m.year,
      month: m.month,
    })),
  };
}

interface RawMyTrendingSnapshot {
  snapshot_id: number;
  user_id: number;
  week_start: string;
  rank: number;
  score: number;
  snapshot_at: string;
  detail: RawTrendingUser['detail'];
}

export interface MyTrendingSnapshot {
  snapshotId: number;
  userId: number;
  weekStart: string;
  rank: number;
  score: number;
  snapshotAt: string;
  received: TrendingUserReceived;
  given: TrendingUserGiven;
}

export async function getUserTrendingHistory(
  token: string,
  userId: number,
  startDate?: string,
  endDate?: string,
): Promise<MyTrendingHistoryResult> {
  const qs = new URLSearchParams();
  if (startDate && endDate) {
    qs.set('start_date', startDate);
    qs.set('end_date', endDate);
  }
  const path = `/api/trending-users/users/${userId}/history${qs.toString() ? `?${qs}` : ''}`;
  const raw = await api.get<RawMyTrendingHistoryResponse>(path, token);
  const items = (raw.data ?? []).map<MyTrendingHistoryItem>((r) => ({
    snapshotId: r.snapshot_id,
    weekStart: r.week_start,
    rank: r.rank,
    score: r.score,
    received: {
      likes: r.detail.received.likes,
      comments: r.detail.received.comments,
      bookmarks: r.detail.received.bookmarks,
      reposts: r.detail.received.reposts,
      threadCount: r.detail.received.thread_count,
    },
    given: {
      likes: r.detail.given.likes,
      bookmarks: r.detail.given.bookmarks,
      comments: r.detail.given.comments,
      posts: r.detail.given.posts,
    },
  }));
  return {
    data: items,
    startDate: raw.meta.start_date,
    endDate: raw.meta.end_date,
    availableMonths: (raw.meta.available_months ?? []).map((m) => ({
      year: m.year,
      month: m.month,
    })),
  };
}

interface RawMutualCompareUser {
  userId: number;
  username: string;
  name: string;
  profile: string;
}

interface RawMutualCompareSearchResponse {
  data: RawMutualCompareUser[];
}

export interface MutualCompareUser {
  userId: number;
  username: string;
  name: string;
  profile: string;
}

export async function searchMutualCompareUsers(
  token: string,
  query: string,
  limit = 10,
): Promise<MutualCompareUser[]> {
  const qs = new URLSearchParams();
  if (query) qs.set('q', query);
  qs.set('limit', String(limit));
  const raw = await api.get<RawMutualCompareSearchResponse>(
    `/api/trending-users/mutuals?${qs.toString()}`,
    token,
  );
  return (raw.data ?? []).map((u) => ({
    userId: u.userId,
    username: u.username,
    name: u.name,
    profile: u.profile,
  }));
}

export async function getMyTrendingSnapshot(
  token: string,
  snapshotId: number,
): Promise<MyTrendingSnapshot> {
  const raw = await api.get<RawMyTrendingSnapshot>(
    `/api/trending-users/snapshots/${snapshotId}`,
    token,
  );
  return {
    snapshotId: raw.snapshot_id,
    userId: raw.user_id,
    weekStart: raw.week_start,
    rank: raw.rank,
    score: raw.score,
    snapshotAt: raw.snapshot_at,
    received: {
      likes: raw.detail.received.likes,
      comments: raw.detail.received.comments,
      bookmarks: raw.detail.received.bookmarks,
      reposts: raw.detail.received.reposts,
      threadCount: raw.detail.received.thread_count,
    },
    given: {
      likes: raw.detail.given.likes,
      bookmarks: raw.detail.given.bookmarks,
      comments: raw.detail.given.comments,
      posts: raw.detail.given.posts,
    },
  };
}
