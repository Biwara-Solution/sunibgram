import { useQueryClient, type InfiniteData, createQuery, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import {
  deleteEvent,
  findEvents,
  getEvent,
  getEventPosts,
  joinEvent,
  pinEventPost,
  saveEvent,
  type EventDetail,
  type EventFields,
  type EventFilters,
  type EventItem,
} from '#lib/services/events.ts';
import type { FoundPage } from '#lib/services/explore.ts';
import type { ThreadItem } from '#lib/services/threads.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { patchPost, postIdOf } from '#lib/threadCache.ts';
import { toastError } from '#lib/toastError.ts';
import { usePostList } from './usePostList.svelte.ts';

export function useEvents(filters: () => EventFilters) {
  return usePostList(
    () => ['events', 'list', filters()],
    (params, token) => findEvents(filters(), params, token),
  );
}

export function useFoundEvents(q: () => string) {
  return usePostList(
    () => ['events', 'search', q()],
    (params, token) => findEvents({ q: q() }, params, token),
  );
}

/** The next three, for the column beside the page. */
export function useNextEvents() {
  return createQuery(() => ({
    queryKey: ['events', 'next'],
    queryFn: () => findEvents({ when: 'upcoming' }, { limit: 3 }, auth.token!),
    enabled: !!auth.token,
    staleTime: 5 * 60_000,
    select: ({ data }) => data,
  }));
}

/** The events that the reader can write a post about. */
export function useJoinedEvents() {
  return createQuery(() => ({
    queryKey: ['events', 'joined'],
    queryFn: () => findEvents({ show: 'joined' }, { limit: 20 }, auth.token!),
    enabled: !!auth.token,
    staleTime: 60_000,
    select: ({ data }) => data.filter((event) => event.status === 'approved'),
  }));
}

export function useEvent(id: () => string) {
  return createQuery(() => ({
    queryKey: ['event', id()],
    queryFn: () => getEvent(id(), auth.token!),
    enabled: !!auth.token,
  }));
}

/** The pinned post of the organiser is the first one. */
export function useEventPosts(id: () => string) {
  return usePostList(
    () => ['event', id(), 'threads'],
    (params, token) => getEventPosts(id(), params, token),
  );
}

/** Joins or leaves. The button changes at once, and no row moves under a finger. */
export function useJoinEvent(id: () => string) {
  const queryClient = useQueryClient();
  const show = (isJoined: boolean) => {
    queryClient.setQueriesData<InfiniteData<FoundPage<EventItem>> | FoundPage<EventItem>>(
      { queryKey: ['events'] },
      (old) => {
        const change = <T extends FoundPage<EventItem>>(page: T): T => ({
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

/** Creates an event, or changes the one with this id. */
export function useSaveEvent(id: () => string | undefined = () => undefined) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (fields: EventFields) => saveEvent(id(), fields, auth.token!),
    onSuccess: (event) => {
      void queryClient.invalidateQueries({ queryKey: ['event', event.id], exact: true });
      void queryClient.invalidateQueries({ queryKey: ['events'] });
    },
  }));
}

export function useDeleteEvent(id: () => string) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => deleteEvent(id(), auth.token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['events'] }),
  }));
}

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
