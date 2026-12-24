import { createQuery } from '@tanstack/svelte-query';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getTopics } from './hashtags.ts';

export function useTopics() {
  return createQuery(() => ({
    queryKey: ['explore', 'topics'],
    queryFn: () => getTopics(auth.token!),
    enabled: !!auth.token,
    staleTime: 5 * 60_000,
  }));
}
