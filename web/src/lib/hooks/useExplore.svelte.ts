import { createQuery } from '@tanstack/svelte-query';
import { getSuggestedPeople, getSuggestedPeoplePreview, getOnboardingPeople } from '#lib/services/explore.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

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

// Onboarding follow gate — one query for both idle (q='') and search.
export function useOnboardingPeople(q: () => string) {
  return createQuery(() => ({
    queryKey: ['onboarding-people', q()],
    queryFn: () => {
      if (!auth.token) throw new Error('Not authenticated');
      return getOnboardingPeople(auth.token, q());
    },
    enabled: auth.token !== null,
    // Rows stay where they are while someone follows people.
    staleTime: Infinity,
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
