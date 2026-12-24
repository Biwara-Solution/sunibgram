import type { QueryClient } from '@tanstack/svelte-query';

/** The page of the community loads again. A list of communities does so when it opens, so no row moves under a finger. */
export function refresh(queryClient: QueryClient, id: number) {
  void queryClient.invalidateQueries({ queryKey: ['community', id], exact: true });
  void queryClient.invalidateQueries({ queryKey: ['community', id, 'people'] });
  void queryClient.invalidateQueries({ queryKey: ['community', id, 'banned'] });
  void queryClient.invalidateQueries({ queryKey: ['communities'], refetchType: 'none' });
}
