<script lang="ts">
  import { goto } from '$app/navigation';
  import { useCreatePrivateRoom } from './useOpenChat.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { toastError } from '#lib/platform/errors/toastError.ts';

  /** Opens the conversation with someone, and starts it when there is none. */
  let { userId, class: className = 'button is-small' }: { userId: number; class?: string } = $props();
  const open = useCreatePrivateRoom();
</script>

<button
  type="button"
  class={className}
  {...offWhile(open.isPending)}
  onclick={() =>
    open.mutate(userId, {
      onSuccess: ({ room_id }) => goto(`/messages?room=${room_id}`),
      onError: (error) => toastError(error, "Couldn't open the conversation."),
    })}
>
  Message
</button>
