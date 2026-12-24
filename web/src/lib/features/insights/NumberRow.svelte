<script lang="ts">
  import { exact } from './parts.ts';

  let { label, text, value }: { label: string; text?: string; value: number } = $props();
</script>

<div>
  <dt>
    {label}
    {#if text}
      <span>{text}</span>
    {/if}
  </dt>
  <dd>{exact(value)}</dd>
</div>
