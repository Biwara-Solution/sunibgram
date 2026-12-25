import { createQuery } from '@tanstack/svelte-query';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getOnboardingPeople } from './people.ts';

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
