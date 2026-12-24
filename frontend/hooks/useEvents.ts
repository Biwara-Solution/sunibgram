'use client';

import { useMutation, useQuery, useQueryClient, type InfiniteData } from '@tanstack/react-query';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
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
} from '@/lib/services/events';
import type { FoundPage } from '@/lib/services/explore';
import type { ThreadItem } from '@/lib/services/threads';
import { patchPost, postIdOf } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';
import { usePostList } from './usePostList';

export function useEvents(filters: EventFilters) {
  return usePostList(['events', 'list', filters], (params, token) => findEvents(filters, params, token));
}

export function useFoundEvents(q: string) {
  return usePostList(['events', 'search', q], (params, token) => findEvents({ q }, params, token));
}

/** The next three, for the column beside the page. */
export function useNextEvents() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['events', 'next'],
    queryFn: () => findEvents({ when: 'upcoming' }, { limit: 3 }, token!),
    enabled: !!token,
    staleTime: 5 * 60_000,
    select: ({ data }) => data,
  });
}

/** The events that the reader can write a post about. */
export function useJoinedEvents() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['events', 'joined'],
    queryFn: () => findEvents({ show: 'joined' }, { limit: 20 }, token!),
    enabled: !!token,
    staleTime: 60_000,
    select: ({ data }) => data.filter((event) => event.status === 'approved'),
  });
}

export function useEvent(id: string) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['event', id],
    queryFn: () => getEvent(id, token!),
    enabled: !!token,
  });
}

/** The pinned post of the organiser is the first one. */
export function useEventPosts(id: string) {
  return usePostList(['event', id, 'threads'], (params, token) => getEventPosts(id, params, token));
}

/** Joins or leaves. The button changes at once, and no row moves under a finger. */
export function useJoinEvent(id: string) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const show = (isJoined: boolean) => {
    queryClient.setQueriesData<InfiniteData<FoundPage<EventItem>> | FoundPage<EventItem>>({ queryKey: ['events'] }, (old) => {
      const change = <T extends FoundPage<EventItem>>(page: T): T => ({
        ...page,
        data: page.data.map((event) => (event.id === id ? { ...event, is_joined: isJoined } : event)),
      });
      if (!old) return old;
      return 'pages' in old ? { ...old, pages: old.pages.map(change) } : change(old);
    });
    queryClient.setQueryData<EventDetail>(['event', id], (old) => old && { ...old, is_joined: isJoined });
  };
  return useMutation({
    mutationFn: (on: boolean) => joinEvent(id, on, token!),
    onMutate: show,
    onError: (error, on) => {
      show(!on);
      toast.error(errorText(error, on ? "Couldn't join. Try again." : "Couldn't leave. Try again."));
    },
    onSettled: () => queryClient.invalidateQueries({ queryKey: ['events'], refetchType: 'none' }),
  });
}

/** Creates an event, or changes the one with this id. */
export function useSaveEvent(id?: string) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (fields: EventFields) => saveEvent(id, fields, token!),
    onSuccess: (event) => {
      void queryClient.invalidateQueries({ queryKey: ['event', event.id], exact: true });
      void queryClient.invalidateQueries({ queryKey: ['events'] });
    },
  });
}

export function useDeleteEvent(id: string) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => deleteEvent(id, token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['events'] }),
  });
}

export function usePinEventPost(post: ThreadItem) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const eventId = post.event_id ?? '';
  const id = postIdOf(post);
  const on = !post.pinned_by_event_admin;
  return useMutation({
    mutationFn: () => pinEventPost(eventId, id, on, token!),
    onSuccess: () => {
      patchPost(queryClient, id, (item) => ({ ...item, pinned_by_event_admin: on }));
      void queryClient.invalidateQueries({ queryKey: ['event', eventId, 'threads'] });
      toast(on ? 'Pinned in the event' : 'Unpinned');
    },
    onError: (error) => toast.error(errorText(error, "Couldn't change the pin")),
  });
}
