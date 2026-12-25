import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { patchPostsBy, postIdOf } from '#lib/features/posts/threadCache.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { pinThread } from './api.ts';

/** Puts the reader's own post on top of their profile, in place of the one that was there. */
export function usePinPost(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  return createMutation(() => ({
    mutationFn: (on: boolean) => pinThread(id, on, auth.token!),
    onSuccess: (_data, on) => {
      patchPostsBy(queryClient, post().author.id, (item) => ({ ...item, is_pin: on && postIdOf(item) === id }));
      void queryClient.invalidateQueries({ queryKey: ['threads', 'me'], exact: true });
      toast(on ? 'Pinned to your profile' : 'Unpinned');
    },
    onError: (error) => toastError(error, "Couldn't change the pin."),
  }));
}
