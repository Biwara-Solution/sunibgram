<script lang="ts">
  import type { Snippet } from 'svelte';
  import DialogShell from './DialogShell.svelte';

  interface Props {
    title: string;
    closeLabel?: string;
    /** Sits at the right of the title. */
    action?: Snippet;
    footer?: Snippet;
    width?: number;
    class?: string;
    onClose: () => void;
    children: Snippet;
  }
  let { title, closeLabel = 'Close', action, footer, width = 580, class: className, onClose, children }: Props = $props();
  const id = $props.id();
</script>

<DialogShell labelledBy={id} class={className} {width} {onClose}>
  <div class="dialog-frame">
    <header class="dialog-head">
      <button type="button" class="button is-plain" onclick={onClose}>{closeLabel}</button>
      <h2 {id}>{title}</h2>
      <span>{@render action?.()}</span>
    </header>
    <div class="dialog-body">{@render children()}</div>
    {#if footer}<footer class="dialog-foot">{@render footer()}</footer>{/if}
  </div>
</DialogShell>
