import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { CommunityEvent, CommunityEventFields } from '#lib/features/community-events/event.ts';
import { sendOnce } from '#lib/platform/api/sendOnce.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { createCommunityEvent, deleteCommunityEvent, updateCommunityEvent } from './api.ts';

/** Creates an event in the community, or changes the one with this id. */
export function useSaveCommunityEvent(communityId: () => number, id: () => number | undefined = () => undefined) {
  const queryClient = useQueryClient();
  const once = sendOnce();
  return createMutation(() => ({
    mutationFn: (fields: CommunityEventFields) => {
      const known = id();
      if (known) return updateCommunityEvent(known, fields, auth.token!);
      return once([communityId(), fields], (key) => createCommunityEvent(communityId(), fields, auth.token!, key));
    },
    onSuccess: (event) => {
      void queryClient.invalidateQueries({ queryKey: ['community-event', event.id], exact: true });
      void queryClient.invalidateQueries({ queryKey: ['community-events', communityId()] });
    },
  }));
}

export function useDeleteCommunityEvent(options: () => CommunityEvent) {
  const { id, community_id } = $derived(options());
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => deleteCommunityEvent(id, auth.token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['community-events', community_id] }),
  }));
}
