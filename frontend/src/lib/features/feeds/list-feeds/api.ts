import { PATH, type FeedList } from '#lib/features/feeds/feed.ts';
import { api } from '#lib/platform/api/api.ts';

export const getFeeds = (token: string) => api.get<FeedList>(PATH, token);

export const saveFeedOrder = (order: string[], token: string) => api.put<unknown>(`${PATH}/order`, { order }, token);
