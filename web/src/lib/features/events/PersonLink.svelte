<script lang="ts">
  import { nameOf } from '#lib/ui/text/names.ts';

  /** Who made an event. An account that is gone has no profile to open. */
  let { id, name }: { id: number; name: string } = $props();
</script>

{#if !name}
  {nameOf(name)}
{:else}
  <a href={`/profile/${id}`} class="link">
    {name}
  </a>
{/if}
