import { createQuery } from '@tanstack/svelte-query';
import { checkUsernameAvailable } from '#lib/features/auth/sign-up/api.ts';
import { parseTime } from '#lib/platform/time/time.ts';
import { usernameRule } from './rules.ts';

/** The day a locked field opens again, or nothing when it can change now. */
export function lockedUntil(time?: string | null): string | undefined {
  const day = time && parseTime(time);
  if (!day || day.getTime() < Date.now()) return undefined;
  return day.toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
}

/** `data` is false when someone else has it, undefined while that is not known. */
export function useUsernameFree(username: () => string, current: () => string) {
  const wants = $derived(username().trim());
  return createQuery(() => ({
    queryKey: ['username-available', wants],
    queryFn: async ({ signal }) => {
      // Waits for a pause in the typing.
      await new Promise((done) => setTimeout(done, 400));
      signal.throwIfAborted();
      return (await checkUsernameAvailable(wants)).available;
    },
    enabled: wants !== current() && usernameRule.safeParse(wants).success,
    retry: false,
    staleTime: 30_000,
  }));
}
