<script lang="ts">
  import { chat } from '#lib/features/messages/chat.svelte.ts';

  /** Alone here, so a typing event does not draw every message again. */
  let { roomId, myId, names }: { roomId: number; myId: number; names: Map<number, string> } = $props();
  const typing = $derived(chat.typing.get(roomId)?.filter((id) => id !== myId) ?? []);
</script>

<p role="status" class="message-typing">
  {#if typing.length === 1}
    {`${names.get(typing[0]) ?? 'Someone'} is typing`}
  {:else if typing.length > 1}
    {`${typing.length} people are typing`}
  {/if}
</p>
