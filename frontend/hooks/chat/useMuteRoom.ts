'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
import { toggleMuteRoom } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { unreadKey, updateRoom } from './chatCache';

export function useMuteRoom() {
  const queryClient = useQueryClient();
  const token = useAuthStore((s) => s.token);
  const flip = (roomId: number) =>
    updateRoom(queryClient, roomId, (room) => ({ ...room, is_muted: !room.is_muted }));

  return useMutation({
    mutationFn: ({ roomId }: { roomId: number }) => toggleMuteRoom(roomId, token!),
    onMutate: ({ roomId }) => flip(roomId),
    onError: (error, { roomId }) => {
      flip(roomId);
      toast.error(errorText(error, "Couldn't save that. Try again."));
    },
    onSuccess: (data, { roomId }) => {
      updateRoom(queryClient, roomId, (room) => ({ ...room, is_muted: data.is_muted }));
      void queryClient.invalidateQueries({ queryKey: unreadKey });
    },
  });
}
