import { useQueryClient, createQuery, createMutation } from '@tanstack/svelte-query';
import { countOldPosts, getArchive, setArchiveAfter } from '#lib/services/threads.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { usePostList } from './usePostList.svelte.ts';

export function useArchive(q: () => string) {
  return usePostList(
    () => ['archive', q()],
    (params, token) => getArchive(q(), params, token),
  );
}

export function useCountOldPosts(days: () => number) {
  return createQuery(() => ({
    queryKey: ['archive-old', days()],
    queryFn: () => countOldPosts(days(), auth.token!),
    enabled: !!auth.token && days() > 0,
    gcTime: 0,
  }));
}

export function useArchiveAfter() {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (days: number) => setArchiveAfter(days, auth.token!),
    onSuccess: (_, days) => {
      void queryClient.invalidateQueries({ queryKey: ['user-settings', 'me'] });
      if (days === 0) return;
      void queryClient.invalidateQueries({ queryKey: ['archive'] });
      void queryClient.invalidateQueries({ queryKey: ['threads', 'me'] });
    },
  }));
}
