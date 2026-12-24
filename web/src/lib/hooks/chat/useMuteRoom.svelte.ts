import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import { errorText } from '#lib/errorText.ts';
import { toggleMuteRoom } from '#lib/services/chat.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { unreadKey, updateRoom } from './chatCache.ts';

export function useMuteRoom() {
  const queryClient = useQueryClient();
  const flip = (roomId: number) => updateRoom(queryClient, roomId, (room) => ({ ...room, is_muted: !room.is_muted }));
  return createMutation(() => ({
    mutationFn: ({ roomId }: { roomId: number }) => toggleMuteRoom(roomId, auth.token!),
    onMutate: ({ roomId }) => flip(roomId),
    onError: (error, { roomId }) => {
      flip(roomId);
      toast.error(errorText(error, "Couldn't save that. Try again."));
    },
    onSuccess: (data, { roomId }) => {
      updateRoom(queryClient, roomId, (room) => ({ ...room, is_muted: data.is_muted }));
      void queryClient.invalidateQueries({ queryKey: unreadKey });
    },
  }));
}
