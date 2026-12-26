import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { getMyProfile } from '#lib/features/people/my-profile/api.ts';
import { updateMyProfile, type UpdateProfileParams } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { patchPostsBy } from '#lib/features/posts/threadCache.ts';

export function useUpdateProfile() {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (params: UpdateProfileParams) => updateMyProfile(params, auth.token!),
    onSuccess: async (_answer, params) => {
      // Prefix-match invalidation covers ['profile','me'], ['profile', <id>]
      // (own /profile/:id + /about-profile/:id), and the About history list.
      void queryClient.invalidateQueries({ queryKey: ['profile'] });
      void queryClient.invalidateQueries({ queryKey: ['username-history'] });
      if (params.name === undefined && params.username === undefined && !params.avatar && !params.clearAvatar) return;
      // The posts that are loaded get the new name and photo, so no list is downloaded again.
      // The answer to the save has only a message, so the profile is asked for.
      try {
        const me = await queryClient.fetchQuery({
          queryKey: ['profile', 'me'],
          queryFn: () => getMyProfile(auth.token!),
        });
        patchPostsBy(queryClient, me.id, (post) => ({
          ...post,
          author: { ...post.author, name: me.name ?? post.author.name, username: me.username, avatar_url: me.avatar },
        }));
      } catch {
        void queryClient.invalidateQueries({ queryKey: ['threads'] });
      }
    },
  }));
}
