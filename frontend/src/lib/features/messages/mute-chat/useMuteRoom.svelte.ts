import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toggleMuteRoom } from './api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { unreadKey, updateRoom } from '#lib/features/messages/chatCache.ts';

export function useMuteRoom() {
  const queryClient = useQueryClient();
  const flip = (roomId: number) => updateRoom(queryClient, roomId, (room) => ({ ...room, is_muted: !room.is_muted }));
  return createMutation(() => ({
    mutationFn: ({ roomId }: { roomId: number }) => toggleMuteRoom(roomId, auth.token!),
    onMutate: ({ roomId }) => flip(roomId),
    onError: (error, { roomId }) => {
      flip(roomId);
      toastError(error, "Couldn't save that.");
    },
    onSuccess: (data, { roomId }) => {
      updateRoom(queryClient, roomId, (room) => ({ ...room, is_muted: data.is_muted }));
      void queryClient.invalidateQueries({ queryKey: unreadKey });
    },
  }));
}
