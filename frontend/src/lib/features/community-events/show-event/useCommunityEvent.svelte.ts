import { createQuery } from '@tanstack/svelte-query';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getCommunityEvent } from './api.ts';

export function useCommunityEvent(id: () => number) {
  return createQuery(() => ({
    queryKey: ['community-event', id()],
    queryFn: () => getCommunityEvent(id(), auth.token!),
    enabled: !!auth.token && id() > 0,
  }));
}
