'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { recordShareCopy, shareViaChat, type ShareViaChatParams } from '@/lib/services/share';
import { buildThreadShareUrl } from '@/lib/shareUrl';
import { addToCount } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';

export function useCopyLink(postId: number) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return async () => {
    try {
      await navigator.clipboard.writeText(buildThreadShareUrl(postId));
    } catch {
      toast.error("Couldn't copy the link");
      return;
    }
    toast('Link copied');
    // The number of shares is not worth an error when the link is already copied.
    recordShareCopy(postId, token!).then(
      () => addToCount(queryClient, postId, 'shares', 1),
      () => {},
    );
  };
}

export function useShareViaChat() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (params: ShareViaChatParams) => shareViaChat(params, token!),
    onSuccess: (_data, { threadId }) => addToCount(queryClient, Number(threadId), 'shares', 1),
  });
}
