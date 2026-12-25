import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { EventFields } from '#lib/features/events/event.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { saveEvent } from './api.ts';

/** Creates an event, or changes the one with this id. */
export function useSaveEvent(id: () => string | undefined = () => undefined) {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (fields: EventFields) => saveEvent(id(), fields, auth.token!),
    onSuccess: (event) => {
      void queryClient.invalidateQueries({ queryKey: ['event', event.id], exact: true });
      void queryClient.invalidateQueries({ queryKey: ['events'] });
    },
  }));
}
