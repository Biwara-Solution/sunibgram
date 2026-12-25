import { createQuery } from '@tanstack/svelte-query';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getEvent, getEventPosts } from './api.ts';

export function useEvent(id: () => string) {
  return createQuery(() => ({
    queryKey: ['event', id()],
    queryFn: () => getEvent(id(), auth.token!),
    enabled: !!auth.token,
  }));
}

/** The pinned post of the organiser is the first one. */
export function useEventPosts(id: () => string) {
  return usePages(
    () => ['event', id(), 'threads'],
    (params, token) => getEventPosts(id(), params, token),
  );
}
