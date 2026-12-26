import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import { joinedKey } from '#lib/features/communities/list-communities/useCommunities.svelte.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { keepCommunityOnTop } from './api.ts';

export function useKeepOnTop(id: () => number) {
  const queryClient = useQueryClient();
  const mutation = createMutation(() => ({
    mutationFn: (on: boolean) => keepCommunityOnTop(id(), on, auth.token!),
    onSuccess: (_data, on) => {
      void queryClient.invalidateQueries({ queryKey: joinedKey });
      toast(on ? 'On top of your communities' : 'Not on top any more');
    },
    onError: (error, on) => toastError(error, "Couldn't change your list.", () => mutation.mutate(on)),
  }));
  return mutation;
}
