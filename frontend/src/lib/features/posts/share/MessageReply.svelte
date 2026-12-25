<script lang="ts">
  import { goto } from '$app/navigation';
  import { toast } from 'svelte-sonner';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useShareViaChat } from './useShareThread.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import type { ThreadItem } from '#lib/features/posts/post.ts';
  import { postIdOf } from '#lib/features/posts/threadCache.ts';
  import QuotedPost from '#lib/features/posts/view/QuotedPost.svelte';

  /** Answers a 24-hour post. Only its author reads it, in Messages. */
  let { post, onClose }: { post: ThreadItem; onClose: () => void } = $props();
  const send = useShareViaChat();
  let text = $state('');
  const { id: authorId, username } = $derived(post.author);
</script>

<Modal title="Reply in a message" closeLabel="Cancel" width={460} {onClose}>
  {#snippet footer()}
    <button
      type="button"
      class="button is-solid"
      style:margin-left="auto"
      {...offWhile(!text.trim() || send.isPending)}
      onclick={() =>
        send.mutate(
          { threadId: postIdOf(post), userIds: [authorId], message: text },
          {
            onSuccess: () => {
              onClose();
              toast(`Sent to ${username}`, { action: { label: 'View', onClick: () => goto('/messages') } });
            },
          },
        )}
    >
      {send.isPending ? 'Sending' : 'Send'}
    </button>
  {/snippet}
  <div style:padding="6px 20px 16px">
    <QuotedPost id={postIdOf(post)} {post} still />
    <label class="field" style:margin-top="16px">
      <span>Message to {username}</span>
      <textarea data-autofocus rows={3} maxlength={5000} value={text} oninput={(e) => (text = e.currentTarget.value)}
      ></textarea>
    </label>
    {#if send.isError}
      <Problem>
        Not sent. {errorText(send.error, 'Try again.')}
      </Problem>
    {/if}
  </div>
</Modal>
