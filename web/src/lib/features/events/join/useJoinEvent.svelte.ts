import { useQueryClient, createMutation, type InfiniteData } from '@tanstack/svelte-query';
import type { EventDetail, EventItem } from '#lib/features/events/event.ts';
import type { ListPage } from '#lib/platform/lists/cursor.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { joinEvent } from './api.ts';

/** Joins or leaves. The button changes at once, and no row moves under a finger. */
export function useJoinEvent(id: () => string) {
  const queryClient = useQueryClient();
  const show = (isJoined: boolean) => {
    queryClient.setQueriesData<InfiniteData<ListPage<EventItem>> | ListPage<EventItem>>(
      { queryKey: ['events'] },
      (old) => {
        const change = <T extends ListPage<EventItem>>(page: T): T => ({
          ...page,
          data: page.data.map((event) => (event.id === id() ? { ...event, is_joined: isJoined } : event)),
        });
        if (!old) return old;
        return 'pages' in old ? { ...old, pages: old.pages.map(change) } : change(old);
      },
    );
    queryClient.setQueryData<EventDetail>(['event', id()], (old) => old && { ...old, is_joined: isJoined });
  };
  const mutation = createMutation(() => ({
    mutationFn: (on: boolean) => joinEvent(id(), on, auth.token!),
    onMutate: show,
    onError: (error, on) => {
      show(!on);
      toastError(error, on ? "Couldn't join." : "Couldn't leave.", () => mutation.mutate(on));
    },
    onSettled: () => queryClient.invalidateQueries({ queryKey: ['events'], refetchType: 'none' }),
  }));
  return mutation;
}
