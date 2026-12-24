import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { completeOnboarding } from '#lib/services/profile.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

// Marks first-time onboarding complete. On success the profile is refetched so
// the gate (onboarding_completed) flips and the blocking modal unmounts.
export function useCompleteOnboarding() {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => {
      if (!auth.token) throw new Error('Not authenticated');
      return completeOnboarding(auth.token);
    },
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ['profile', 'me'] });
    },
  }));
}
