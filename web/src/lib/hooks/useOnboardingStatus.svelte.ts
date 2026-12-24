import { createQuery } from '@tanstack/svelte-query';
import { getOnboardingStatus } from '#lib/services/profile.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

// Sizes the first-time follow gate. `requiredFollows` is the target capped at
// the followable pool (0 when no one is followable → gate is skippable).
export function useOnboardingStatus() {
  return createQuery(() => ({
    queryKey: ['onboarding', 'status'],
    queryFn: () => {
      if (!auth.token) throw new Error('Not authenticated');
      return getOnboardingStatus(auth.token);
    },
    enabled: auth.token !== null,
  }));
}
