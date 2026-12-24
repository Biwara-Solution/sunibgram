<script lang="ts">
  import type { Snippet } from 'svelte';
  import DialogShell from '#lib/components/ui/DialogShell.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';

  /** One record of a list, at the right side of the window. */
  let {
    title,
    text,
    footer,
    onClose,
    children,
  }: {
    title: string;
    text: string;
    footer?: Snippet;
    onClose: () => void;
    children: Snippet;
  } = $props();
  const id = $props.id();
</script>

<DialogShell labelledBy={id} class="adm-sheet" {onClose}>
  <div>
    <header>
      <div>
        <h2 {id}>{title}</h2>
        <p>{text}</p>
      </div>
      <button type="button" class="icon-button" aria-label="Close" onclick={onClose}>
        <Icon name="X" size={18} />
      </button>
    </header>
    <div class="adm-sheet-body">{@render children()}</div>
    {#if footer}
      <footer>{@render footer?.()}</footer>
    {/if}
  </div>
</DialogShell>
