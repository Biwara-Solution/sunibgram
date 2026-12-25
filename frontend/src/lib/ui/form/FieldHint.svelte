<script lang="ts">
  /** What fits in a field, under it, or what is wrong with it. */
  let { id, text, error }: { id: string; text: string; error?: string } = $props();
</script>

<small {id} role={error ? 'alert' : undefined} class={error ? 'error-text' : undefined}>
  {error ?? text}
</small>
