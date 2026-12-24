import { createQuery } from '@tanstack/svelte-query';
import { searchMentions, type MentionUser } from '#lib/services/threads.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

export function useMentionSearch(query: () => string, enabled: () => boolean) {
  const trimmed = $derived(query().trim());
  return createQuery<MentionUser[]>(() => ({
    queryKey: ['mentions', trimmed],
    queryFn: () => searchMentions(trimmed, auth.token!),
    enabled: enabled() && trimmed.length > 0 && auth.token !== null,
    staleTime: 30_000,
  }));
}
