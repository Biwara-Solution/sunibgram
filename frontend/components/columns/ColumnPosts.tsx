'use client';

import { useQuery, useQueryClient, type InfiniteData, type QueryKey } from '@tanstack/react-query';
import { useEffect, useRef } from 'react';
import { PostList } from '@/components/feed/PostList';
import { AlertTriangle } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { reloadFromTop, usePostList } from '@/hooks/usePostList';
import { ApiError } from '@/lib/api';
import { searchPosts } from '@/lib/services/explore';
import { getFeedPosts } from '@/lib/services/feeds';
import type { ViewPlace } from '@/lib/services/insights';
import {
  getBookmarks,
  getFacultyThreads,
  getFeedNewCount,
  getFollowingThreads,
  getLikes,
  getMyThreads,
  getThreads,
  type CursorParams,
  type ThreadListResponse,
} from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';
import type { Column } from '@/stores/columnsStore';

const MINUTE = 60_000;

interface Source {
  /** The same key as the page with these posts, so both share them. */
  key: QueryKey;
  fetch: (params: CursorParams, token: string) => Promise<ThreadListResponse>;
  seenIn: ViewPlace;
  empty: [title: string, text: string];
  freshFor?: number;
}

export type PostColumn = Exclude<Column['kind'], 'activity' | 'insights'>;

/** Saved and Liked change only by what the reader does. */
export const canBeLive = (kind: Column['kind']) => !['activity', 'insights', 'saved', 'liked'].includes(kind);

function sourceOf(kind: PostColumn, value: string, name: string, facultyId: number): Source {
  switch (kind) {
    case 'for-you':
      return {
        key: ['threads', 'feed'],
        fetch: getThreads,
        seenIn: 'for_you',
        empty: ['Your feed starts with people', 'Follow a few students or join a community.'],
        freshFor: 30 * MINUTE,
      };
    case 'following':
      return {
        key: ['threads', 'following'],
        fetch: getFollowingThreads,
        seenIn: 'following',
        empty: ['No posts yet', 'Posts from people you follow show here, newest first.'],
      };
    case 'faculty':
      return {
        key: ['threads', 'faculty', facultyId],
        fetch: (params, token) => getFacultyThreads(facultyId, params, token),
        seenIn: 'faculty',
        empty: ['No posts yet', 'Nobody in your faculty has posted.'],
      };
    case 'feed':
      return {
        key: ['feeds', 'posts', Number(value)],
        fetch: (params, token) => getFeedPosts(Number(value), params, token),
        seenIn: 'other',
        empty: ['No posts in this feed yet', 'New ones show here, newest first.'],
      };
    case 'search':
      return {
        key: ['explore', 'found', 'latest', value, {}],
        fetch: (params, token) => searchPosts('latest', value, {}, params, token),
        seenIn: 'search',
        empty: [`Nothing for "${value}"`, 'New posts with these words show here.'],
      };
    case 'profile':
      return {
        key: ['threads', Number(value)],
        fetch: (params, token) => getMyThreads(value, params, token),
        seenIn: 'profile',
        empty: ['No posts here', `${name} has not posted yet, or shows posts only to followers.`],
      };
    case 'saved':
      return {
        key: ['bookmarks', 'me'],
        fetch: getBookmarks,
        seenIn: 'other',
        empty: ['Nothing saved yet', 'Tap the bookmark under a post to keep it here.'],
      };
    case 'liked':
      return { key: ['likes', 'me'], fetch: getLikes, seenIn: 'other', empty: ['No likes yet', 'Posts you like collect here.'] };
  }
}

interface ColumnPostsProps {
  kind: PostColumn;
  value: string;
  name: string;
  live: boolean;
  facultyId: number;
  onRemove: () => void;
}

export function ColumnPosts({ kind, value, name, live, facultyId, onRemove }: ColumnPostsProps) {
  const top = useRef<HTMLDivElement>(null);
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const { key, fetch, seenIn, empty, freshFor } = sourceOf(kind, value, name, facultyId);
  const query = usePostList(key, fetch, { freshFor });
  const checkKey = ['column-news', ...key];

  const { data: hasNew, dataUpdatedAt } = useQuery({
    queryKey: checkKey,
    queryFn: async () => {
      const loaded = queryClient.getQueryData<InfiniteData<ThreadListResponse>>(key)?.pages ?? [];
      if (kind === 'for-you') return (await getFeedNewCount(loaded[0]?.meta.last_id ?? 0, token!)).count > 0;
      const known = new Set(loaded.flatMap((page) => page.data.map((post) => post.id)));
      return (await fetch({ limit: 3 }, token!)).data.some((post) => !known.has(post.id));
    },
    enabled: !!token && query.isSuccess && canBeLive(kind),
    initialData: false,
    // The list was just loaded, so the first look can wait.
    staleTime: MINUTE,
    refetchInterval: live ? MINUTE : 3 * MINUTE,
    gcTime: 0,
    retry: false,
  });

  const showNew = () => {
    top.current?.parentElement?.scrollTo({ top: 0 });
    queryClient.setQueryData(checkKey, false);
    reloadFromTop(queryClient, key);
  };

  // Only at the top, so the text never moves while someone reads.
  useEffect(() => {
    if (hasNew && live && (top.current?.parentElement?.scrollTop ?? 0) < 10) showNew();
    // Each look at the server is a new chance.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [hasNew, live, dataUpdatedAt]);

  const isGone = kind === 'feed' && query.error instanceof ApiError && query.error.status === 404;
  return (
    <>
      <div ref={top} />
      {hasNew && (
        <div className="new-posts">
          <button type="button" className="button" onClick={showNew}>
            Show new posts
          </button>
        </div>
      )}
      <PostList
        name={`column-${kind}-${value}`}
        seenIn={seenIn}
        query={query}
        empty={<Empty title={empty[0]} text={empty[1]} />}
        failed={
          isGone ? (
            <Empty title="No feed here" text="It was deleted, or its owner does not share it.">
              <button type="button" className="button" onClick={onRemove}>
                Remove column
              </button>
            </Empty>
          ) : (
            <Empty icon={<AlertTriangle size={26} />} title={`Couldn't load ${name}`}>
              <button type="button" className="button is-solid" onClick={() => void query.refetch()}>
                Try again
              </button>
            </Empty>
          )
        }
      />
    </>
  );
}
