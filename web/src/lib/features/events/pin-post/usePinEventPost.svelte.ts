import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { patchPost, postIdOf } from '#lib/features/posts/threadCache.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { pinEventPost } from './api.ts';

export function usePinEventPost(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const eventId = $derived(post().event_id ?? '');
  const id = $derived(postIdOf(post()));
  const on = $derived(!post().pinned_by_event_admin);
  return createMutation(() => ({
    mutationFn: () => pinEventPost(eventId, id, on, auth.token!),
    onSuccess: () => {
      patchPost(queryClient, id, (item) => ({ ...item, pinned_by_event_admin: on }));
      void queryClient.invalidateQueries({ queryKey: ['event', eventId, 'threads'] });
      toast(on ? 'Pinned in the event' : 'Unpinned');
    },
    onError: (error) => toastError(error, "Couldn't change the pin."),
  }));
}
