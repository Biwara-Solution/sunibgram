'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { getMyProfile, updateMyProfile, type UpdateProfileParams } from '@/lib/services/profile';
import { patchPostsBy } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';

export function useUpdateProfile() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (params: UpdateProfileParams) => updateMyProfile(params, token!),
    onSuccess: async (_answer, params) => {
      // Prefix-match invalidation covers ['profile','me'], ['profile', <id>]
      // (own /profile/:id + /about-profile/:id), and the About history list.
      void queryClient.invalidateQueries({ queryKey: ['profile'] });
      void queryClient.invalidateQueries({ queryKey: ['username-history'] });
      if (params.name === undefined && params.username === undefined && !params.avatar && !params.clearAvatar) return;
      // The posts that are loaded get the new name and photo, so no list is downloaded again.
      // The answer to the save has only a message, so the profile is asked for.
      try {
        const me = await queryClient.fetchQuery({ queryKey: ['profile', 'me'], queryFn: () => getMyProfile(token!) });
        patchPostsBy(queryClient, me.id, (post) => ({
          ...post,
          author: { ...post.author, name: me.name ?? post.author.name, username: me.username, avatar_url: me.avatar },
        }));
      } catch {
        void queryClient.invalidateQueries({ queryKey: ['threads'] });
      }
    },
  });
}
