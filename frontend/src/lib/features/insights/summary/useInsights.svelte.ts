import { keepPreviousData, createQuery } from '@tanstack/svelte-query';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getInsights } from './api.ts';

export function useInsights(days: () => number) {
  return createQuery(() => ({
    queryKey: ['insights', days()],
    queryFn: () => getInsights(days(), auth.token!),
    enabled: !!auth.token,
    placeholderData: keepPreviousData,
  }));
}
