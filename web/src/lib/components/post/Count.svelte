<script lang="ts">
  import { shortCount } from '#lib/utils.ts';

  let { n }: { n: number } = $props();
</script>

{#if n > 0}
  <span>{shortCount(n)}</span>
{/if}
