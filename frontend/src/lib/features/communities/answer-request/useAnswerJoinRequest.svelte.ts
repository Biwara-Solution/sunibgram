import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import type { JoinRequest } from '#lib/features/communities/community.ts';
import { refresh } from '#lib/features/communities/refresh.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { answerCommunityJoinRequest } from './api.ts';

export function useAnswerJoinRequest(id: () => number) {
  const queryClient = useQueryClient();
  const key = $derived(['community', id(), 'requests']);
  const mutation = createMutation(() => ({
    mutationFn: ({ person, accept }: { person: JoinRequest; accept: boolean }) =>
      answerCommunityJoinRequest(id(), person.user_id, accept, auth.token!),
    onMutate: async ({ person }) => {
      // A list that is still on its way would put the person back.
      await queryClient.cancelQueries({ queryKey: key });
      queryClient.setQueryData<{ data: JoinRequest[] }>(
        key,
        (old) => old && { data: old.data.filter((other) => other.user_id !== person.user_id) },
      );
    },
    onSuccess: (_data, { person, accept }) => {
      if (accept) toast(`${person.username} joined`);
      refresh(queryClient, id());
      void queryClient.invalidateQueries({ queryKey: ['activity', 'list'], refetchType: 'none' });
    },
    onError: (error, answer) => {
      void queryClient.invalidateQueries({ queryKey: key });
      toastError(error, "Couldn't save your answer.", () => mutation.mutate(answer));
    },
  }));
  return mutation;
}
