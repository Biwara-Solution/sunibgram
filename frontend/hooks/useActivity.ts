'use client';

import { useEffect } from 'react';
import { useMutation, useQuery, useQueryClient, type InfiniteData, type QueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
import { answerCommunityJoinRequest } from '@/lib/services/communities';
import { answerFollowRequest } from '@/lib/services/follows';
import {
  getActivity,
  getNewActivityCount,
  markActivityRead,
  removeActivity,
  type ActivityFilter,
  type ActivityItem,
  type ActivityPage,
} from '@/lib/services/notifications';
import { setLikeNotices, type UserSettings } from '@/lib/services/userSettings';
import { useAuthStore } from '@/stores/authStore';
import { reloadFromTop, usePostList } from './usePostList';

const listsKey = ['activity', 'list'];
const countKey = ['activity', 'new-count'];

// Opening Activity marks it read, so the rows of one visit ask for what was new when it began.
let newSince: number | undefined;

export function useActivity(filter: ActivityFilter | null) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const query = usePostList<ActivityPage>(
    [...listsKey, filter],
    async (params, token) => {
      const page = await getActivity(filter, newSince, params, token);
      newSince ??= page.meta.new_since;
      return page;
    },
    { freshFor: 0 },
  );

  const pages = query.data?.pages;
  const hasUnread = !filter && pages?.length === 1 && !!pages[0].data[0]?.is_new;
  useEffect(() => {
    if (!hasUnread || !token) return;
    markActivityRead(token).then(
      () => queryClient.setQueryData(countKey, 0),
      () => {}, // the number stays, and the next visit tries again
    );
  }, [hasUnread, token, queryClient, query.dataUpdatedAt]);

  return query;
}

/** Call it on the page itself, so changing the filter stays in the same visit. */
export function useActivityVisit() {
  useEffect(
    () => () => {
      newSince = undefined;
    },
    [],
  );
}

export function useNewActivityCount(): number {
  const token = useAuthStore((s) => s.token);
  const { data = 0 } = useQuery({
    queryKey: countKey,
    queryFn: () => getNewActivityCount(token!),
    enabled: !!token,
    staleTime: Infinity,
  });
  return data;
}

/** The first page again, at the top. */
export function activityFromTop(queryClient: QueryClient) {
  window.scrollTo({ top: 0 });
  for (const query of queryClient.getQueryCache().findAll({ queryKey: listsKey, type: 'active' })) {
    reloadFromTop(queryClient, query.queryKey);
  }
}

let waiting = false;

/** Something new came in. Ten likes in the same second are read once. */
export function activityChanged(queryClient: QueryClient) {
  if (waiting) return;
  waiting = true;
  setTimeout(() => {
    waiting = false;
    readActivity(queryClient);
    // Not everybody at the same moment: a reminder reaches all guests of an event at once.
  }, 1000 + Math.random() * 3000);
}

/** A reader who scrolled down keeps their place and sees the number. */
function readActivity(queryClient: QueryClient) {
  void queryClient.invalidateQueries({ queryKey: countKey });
  const isAtTop = window.scrollY < 100 && (document.querySelector('.board-scroll:has(.activity-age)')?.scrollTop ?? 0) < 100;
  if (isAtTop && document.visibilityState === 'visible') activityFromTop(queryClient);
}

export function useActivityActions(item: ActivityItem) {
  const token = useAuthStore((s) => s.token)!;
  const queryClient = useQueryClient();

  const update = (change: (item: ActivityItem) => ActivityItem | null, only?: (item: ActivityItem) => boolean) =>
    queryClient.setQueriesData<InfiniteData<ActivityPage>>({ queryKey: listsKey }, (old) =>
      old && {
        ...old,
        pages: old.pages.map((page) => ({
          ...page,
          data: page.data.flatMap((other) => {
            const chosen = only ? only(other) : other.id === item.id;
            return chosen ? (change(other) ?? []) : other;
          }),
        })),
      },
    );
  const reload = () => void queryClient.invalidateQueries({ queryKey: listsKey });

  const remove = useMutation({
    mutationFn: () => removeActivity(item.id, token),
    onMutate: () => update(() => null),
    onError: () => {
      reload();
      toast.error("Couldn't remove it. Try again.");
    },
  });

  const answer = useMutation({
    mutationFn: (accept: boolean) => {
      const { reference_id: id, actor, type } = item;
      if (type === 'follow_request') return answerFollowRequest(actor.user_id, accept, token);
      return answerCommunityJoinRequest(id, actor.user_id, accept, token);
    },
    onSuccess: (_data, accept) => {
      const follows = item.type === 'follow_request';
      // Someone who follows you now can be followed back from the same row.
      update((row) => (accept && follows ? { ...row, type: 'follow' } : null));
      if (follows) {
        void queryClient.invalidateQueries({ queryKey: ['profile', 'me'] });
        void queryClient.invalidateQueries({ queryKey: ['profile', item.actor.user_id] });
        return;
      }
      void queryClient.invalidateQueries({ queryKey: ['community', item.reference_id] });
      if (accept) toast(`${item.actor.username} joined ${item.title}`);
    },
    onError: (error) => {
      reload();
      toast.error(errorText(error, "Couldn't save your answer. Try again."));
    },
  });

  /** Their rows leave with them. */
  const forgetActor = () => update(() => null, (other) => other.actor.user_id === item.actor.user_id);

  return { remove: remove.mutate, answer: answer.mutate, isAnswering: answer.isPending, forgetActor };
}

/** Likes can stay out of Activity. */
export function useLikeNotices() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const { mutate } = useMutation({
    mutationFn: (on: boolean) => setLikeNotices(on, token!),
    onSuccess: (_data, on) => {
      queryClient.setQueryData<UserSettings>(['user-settings', 'me'], (old) => old && { ...old, like_notices: on });
      void queryClient.invalidateQueries({ queryKey: ['activity'] });
      toast(on ? 'Likes are on' : 'Likes are off', on ? undefined : { action: { label: 'Undo', onClick: () => mutate(true) } });
    },
    onError: () => toast.error("Couldn't save that. Try again."),
  });
  return mutate;
}
