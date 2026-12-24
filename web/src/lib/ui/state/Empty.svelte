<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import type { IconName } from '#lib/ui/icon/icons.ts';

  interface Props {
    title: string;
    text?: string | Snippet;
    icon?: IconName;
    /** One or two buttons that help. */
    children?: Snippet;
  }
  /** For a list with nothing in it, a page that did not load, and a page the reader may not see. */
  let { title, text, icon, children }: Props = $props();
</script>

<div class="empty">
  {#if icon}<Icon name={icon} size={26} />{/if}
  <h2>{title}</h2>
  {#if text}
    <p>{#if typeof text === 'string'}{text}{:else}{@render text()}{/if}</p>
  {/if}
  {#if children}
    <div style="display: flex; flex-wrap: wrap; justify-content: center; gap: 10px">{@render children()}</div>
  {/if}
</div>
