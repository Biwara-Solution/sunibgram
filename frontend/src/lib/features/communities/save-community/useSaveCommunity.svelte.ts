import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { CommunityFields } from '#lib/features/communities/community.ts';
import { refresh } from '#lib/features/communities/refresh.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { createCommunity, updateCommunity } from './api.ts';

/** Creates a community, or changes the one with this id. Gives back the id. */
export function useSaveCommunity(id: () => number | undefined = () => undefined) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async (fields: CommunityFields) => {
      const known = id();
      if (!known) return (await createCommunity(fields, auth.token!)).community_id;
      await updateCommunity(known, fields, auth.token!);
      return known;
    },
    onSuccess: (saved) => refresh(queryClient, saved),
  }));
}
