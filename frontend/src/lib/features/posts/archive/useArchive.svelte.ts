import { useQueryClient, createQuery, createMutation } from '@tanstack/svelte-query';
import { countOldPosts, getArchive, setArchiveAfter } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';

export function useArchive(q: () => string) {
  return usePages(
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
