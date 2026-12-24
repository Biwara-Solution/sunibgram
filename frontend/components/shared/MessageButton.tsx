'use client';

import { useRouter } from 'next/navigation';
import { toast } from 'sonner';
import { useCreatePrivateRoom } from '@/hooks/chat/useCreateChatRoom';
import { errorText } from '@/lib/errorText';
import { offWhile } from '@/lib/offWhile';

/** Opens the conversation with someone, and starts it when there is none. */
export function MessageButton({ userId, className = 'button is-small' }: { userId: number; className?: string }) {
  const router = useRouter();
  const open = useCreatePrivateRoom();
  return (
    <button
      type="button"
      className={className}
      {...offWhile(open.isPending)}
      onClick={() =>
        open.mutate(userId, {
          onSuccess: ({ room_id }) => router.push(`/messages?room=${room_id}`),
          onError: (error) => toast.error(errorText(error, "Couldn't open the conversation.")),
        })
      }
    >
      Message
    </button>
  );
}
