import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import { recordShareCopy, shareViaChat, type ShareViaChatParams } from './share.ts';
import { sendOnce } from '#lib/platform/api/sendOnce.ts';
import { postUrl } from '#lib/ui/link/shareUrl.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { addToCount } from '#lib/features/posts/threadCache.ts';

export function useCopyLink(postId: () => number) {
  const queryClient = useQueryClient();
  return async () => {
    try {
      await navigator.clipboard.writeText(postUrl(postId()));
    } catch {
      toast.error("Couldn't copy the link");
      return;
    }
    toast('Link copied');
    // The number of shares is not worth an error when the link is already copied.
    recordShareCopy(postId(), auth.token!).then(
      () => addToCount(queryClient, postId(), 'shares', 1),
      () => {},
    );
  };
}

export function useShareViaChat() {
  const queryClient = useQueryClient();
  const once = sendOnce();
  return createMutation(() => ({
    mutationFn: (params: ShareViaChatParams) => once(params, (key) => shareViaChat(params, auth.token!, key)),
    onSuccess: (_data, { threadId }) => addToCount(queryClient, Number(threadId), 'shares', 1),
  }));
}
