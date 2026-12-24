import { createQuery } from '@tanstack/svelte-query';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getSuggestedPeople, getSuggestedPeoplePreview } from './api.ts';

export function useSuggestedPeople(limit: () => number = () => 10) {
  return createQuery(() => ({
    queryKey: ['explore', 'suggested-people', limit()],
    queryFn: () => {
      if (!auth.token) throw new Error('Not authenticated');
      return getSuggestedPeople(auth.token, limit());
    },
    enabled: auth.token !== null,
  }));
}

export function useSuggestedPeoplePreview() {
  return createQuery(() => ({
    queryKey: ['explore', 'suggested-preview'],
    queryFn: () => {
      if (!auth.token) throw new Error('Not authenticated');
      return getSuggestedPeoplePreview(auth.token);
    },
    enabled: auth.token !== null,
    staleTime: 5 * 60 * 1000,
  }));
}
