<script lang="ts">
  import { shortCount } from '#lib/ui/text/numbers.ts';

  let { n }: { n: number } = $props();
</script>

{#if n > 0}
  <span>{shortCount(n)}</span>
{/if}
