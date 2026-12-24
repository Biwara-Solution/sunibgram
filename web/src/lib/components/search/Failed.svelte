<script lang="ts">
  import Empty from '#lib/components/ui/Empty.svelte';

  let { onRetry }: { onRetry: () => void } = $props();
</script>

<Empty icon="AlertTriangle" title="Couldn't search" text="Your words are still here.">
  <button type="button" class="button is-solid" onclick={onRetry}> Search again</button>
</Empty>
