<script lang="ts">
  import { useAccountAction } from '#lib/features/people/block-and-mute/useAccountAction.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import type { ChatRoom } from '#lib/features/messages/room.ts';

  let { room }: { room: ChatRoom } = $props();
  const accountActionResult = useAccountAction(
    () => room.other_user?.user_id ?? 0,
    () => room.other_user?.username ?? '',
  );
  const { act, isPending } = $derived(accountActionResult);
</script>

<div class="message-field is-blocked">
  {#if room.blocked_by === 'you'}
    <p>You blocked this account. You cannot message each other.</p>
    <button
      type="button"
      class="button is-small"
      {...offWhile(isPending)}
      onclick={() => act({ kind: 'block', on: false })}
    >
      Unblock
    </button>
  {:else}
    <p>You cannot message this account.</p>
  {/if}
</div>
