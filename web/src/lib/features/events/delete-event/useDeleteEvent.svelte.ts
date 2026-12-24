import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { deleteEvent } from './api.ts';

export function useDeleteEvent(id: () => string) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => deleteEvent(id(), auth.token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['events'] }),
  }));
}
