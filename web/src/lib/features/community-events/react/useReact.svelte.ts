import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { CommunityEvent } from '#lib/features/community-events/event.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { reactToCommunityEvent } from './api.ts';

/** Everyone has one reaction. The same one again takes it back. */
export function useReactToCommunityEvent(options: () => CommunityEvent) {
  const { id, my_reaction: mine } = $derived(options());
  const queryClient = useQueryClient();
  const key = $derived(['community-event', id]);
  return createMutation(() => ({
    mutationFn: (emoji: string) => reactToCommunityEvent(id, emoji, auth.token!),
    onMutate: (emoji) => {
      const before = queryClient.getQueryData<CommunityEvent>(key);
      queryClient.setQueryData<CommunityEvent>(key, (old) => {
        if (!old) return old;
        const next = emoji === mine ? undefined : emoji;
        const counts = new Map(old.reaction_summary.map((r) => [r.emoji, r.count]));
        if (mine) counts.set(mine, (counts.get(mine) ?? 1) - 1);
        if (next) counts.set(next, (counts.get(next) ?? 0) + 1);
        const summary = [...counts].filter(([, count]) => count > 0).map(([e, count]) => ({ emoji: e, count }));
        return { ...old, my_reaction: next, reaction_summary: summary };
      });
      return before;
    },
    onError: (error, _emoji, before) => {
      queryClient.setQueryData(key, before);
      toastError(error, "Couldn't react.");
    },
  }));
}
