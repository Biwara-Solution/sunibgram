<script lang="ts">
  import Empty from '#lib/components/ui/Empty.svelte';

  let { onRetry }: { onRetry: () => void } = $props();
</script>

<Empty icon="AlertTriangle" title="Couldn't load insights" text="Check your connection.">
  <button type="button" class="button is-solid" onclick={onRetry}>Try again</button>
</Empty>
