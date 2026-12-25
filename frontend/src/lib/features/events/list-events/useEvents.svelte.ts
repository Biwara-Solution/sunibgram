import { createQuery } from '@tanstack/svelte-query';
import type { EventFilters } from '#lib/features/events/event.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { findEvents } from './api.ts';

export function useEvents(filters: () => EventFilters) {
  return usePages(
    () => ['events', 'list', filters()],
    (params, token) => findEvents(filters(), params, token),
  );
}

export function useFoundEvents(q: () => string) {
  return usePages(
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
