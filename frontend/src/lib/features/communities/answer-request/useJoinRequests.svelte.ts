import { createQuery } from '@tanstack/svelte-query';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getCommunityJoinRequests } from './api.ts';

export function useJoinRequests(id: () => number, enabled: () => boolean) {
  return createQuery(() => ({
    queryKey: ['community', id(), 'requests'],
    queryFn: () => getCommunityJoinRequests(id(), auth.token!),
    enabled: !!auth.token && enabled(),
    select: ({ data }) => data,
  }));
}
