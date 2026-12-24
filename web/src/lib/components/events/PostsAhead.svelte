<script lang="ts">
  import { useEventPosts } from '#lib/hooks/useEvents.svelte.ts';

  // Asked for together with the event. The server refuses them for itself.
  let { id }: { id: string } = $props();
  useEventPosts(() => id);
</script>
