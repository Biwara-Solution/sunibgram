import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import type { BannedPerson } from '#lib/features/communities/community.ts';
import { refresh } from '#lib/features/communities/refresh.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { banFromCommunity, liftCommunityBan } from './api.ts';

export function useBan(id: () => number) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ userId, reason }: { userId: number; reason: string }) =>
      banFromCommunity(id(), userId, reason, auth.token!),
    onSuccess: () => {
      refresh(queryClient, id());
      void queryClient.invalidateQueries({ queryKey: ['community', id(), 'requests'] });
    },
  }));
}

export function useLiftBan(id: () => number) {
  const queryClient = useQueryClient();
  const banAgainMutation = createMutation(() => ({
    mutationFn: ({ user_id, reason }: BannedPerson) => banFromCommunity(id(), user_id, reason, auth.token!),
    onSuccess: () => refresh(queryClient, id()),
    onError: (error, person) => toastError(error, "Couldn't ban them again.", () => banAgainMutation.mutate(person)),
  }));
  const mutation = createMutation(() => ({
    mutationFn: ({ user_id }: BannedPerson) => liftCommunityBan(id(), user_id, auth.token!),
    onSuccess: (_data, person) => {
      refresh(queryClient, id());
      toast('Ban lifted', { action: { label: 'Undo', onClick: () => banAgainMutation.mutate(person) } });
    },
    onError: (error, person) => {
      refresh(queryClient, id());
      toastError(error, "Couldn't lift the ban.", () => mutation.mutate(person));
    },
  }));
  return mutation;
}
