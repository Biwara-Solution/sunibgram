import { useQueryClient, type InfiniteData, createMutation } from '@tanstack/svelte-query';
import { followedFrom } from './openedFrom.ts';
import type { ExplorePerson } from '#lib/features/explore/found.ts';
import type { ListPage } from '#lib/platform/lists/cursor.ts';
import { followUser, unfollowUser } from './api.ts';
import type { UserProfile } from '#lib/features/people/profile.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { patchPostsBy } from '#lib/features/posts/threadCache.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { requestedKey } from './useFollowRequests.svelte.ts';

/**
 * Follow and unfollow. The screen changes at once, and goes back if the server refuses.
 * Give the post when the button sits on one: its author sees how many followed from there.
 */
export function useFollowUser(userId: () => number, onPost: () => number | undefined = () => undefined) {
  const queryClient = useQueryClient();
  const setFollowing = (is_following: boolean) => {
    const by = is_following ? 1 : -1;
    patchPostsBy(queryClient, userId(), (post) => ({ ...post, is_following }));
    queryClient.setQueriesData<InfiniteData<ListPage<ExplorePerson>>>(
      { queryKey: ['explore', 'found', 'people'] },
      (old) =>
        old && {
          ...old,
          pages: old.pages.map((page) => ({
            ...page,
            data: page.data.map((p) => (p.userId === userId() ? { ...p, isFollowing: is_following } : p)),
          })),
        },
    );
    for (const queryKey of [
      ['explore', 'suggested-people'],
      ['explore', 'suggested-preview'],
    ]) {
      queryClient.setQueriesData<ExplorePerson[]>({ queryKey }, (old) =>
        old?.map((p) => (p.userId === userId() ? { ...p, isFollowing: is_following } : p)),
      );
    }
    queryClient.setQueryData<UserProfile>(
      ['profile', userId()],
      (old) => old && { ...old, is_following, followers_count: Math.max(0, (old.followers_count ?? 0) + by) },
    );
    queryClient.setQueryData<UserProfile>(
      ['profile', 'me'],
      (old) => old && { ...old, following_count: Math.max(0, (old.following_count ?? 0) + by) },
    );
  };
  const setRequested = (requested: boolean) =>
    queryClient.setQueryData<number[]>(requestedKey, (ids = []) => {
      const others = ids.filter((id) => id !== userId());
      return requested ? [...others, userId()] : others;
    });
  const isRequested = () => !!queryClient.getQueryData<number[]>(requestedKey)?.includes(userId());
  const refresh = () => {
    void queryClient.invalidateQueries({ queryKey: ['onboarding', 'status'] });
    void queryClient.invalidateQueries({ queryKey: ['profile', userId()] });
    // An open list keeps its rows, so a wrong tap can be taken back.
    void queryClient.invalidateQueries({ queryKey: ['followers', userId()], refetchType: 'none' });
    void queryClient.invalidateQueries({ queryKey: ['following', auth.user?.id], refetchType: 'none' });
  };
  const follow = createMutation(() => ({
    mutationFn: () => followUser(userId(), auth.token!),
    onMutate: () => {
      const asks = !!queryClient.getQueryData<UserProfile>(['profile', userId()])?.is_private;
      if (asks) setRequested(true);
      else setFollowing(true);
      return { asks };
    },
    onSuccess: ({ requested }, _v, { asks }) => {
      if (!requested) followedFrom(userId(), onPost());
      if (requested !== asks) setFollowing(!requested);
      if (requested || asks) {
        setRequested(requested);
        // The list may have been on its way when this began.
        void queryClient.invalidateQueries({ queryKey: requestedKey });
      }
      refresh();
    },
    onError: (error, _v, context) => {
      if (context?.asks) setRequested(false);
      else setFollowing(false);
      toastError(error, "Couldn't follow.", () => follow.mutate());
    },
  }));
  /** Also takes back a request that nobody answered yet. */
  const unfollow = createMutation(() => ({
    mutationFn: () => unfollowUser(userId(), auth.token!),
    onMutate: () => {
      const asked = isRequested();
      if (asked) setRequested(false);
      else setFollowing(false);
      return { asked };
    },
    onSuccess: refresh,
    onError: (error, _v, context) => {
      if (context?.asked) setRequested(true);
      else setFollowing(true);
      toastError(error, context?.asked ? "Couldn't cancel the request." : "Couldn't unfollow.", () => unfollow.mutate());
    },
  }));
  return { follow, unfollow };
}
