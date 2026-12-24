<script lang="ts">
  /** What is wrong with a field, under it. */
  let { id, text }: { id: string; text?: string } = $props();
</script>

{#if text}
  <small {id} role="alert" class="error-text">
    {text}
  </small>
{/if}
