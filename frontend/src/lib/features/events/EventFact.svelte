<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import type { IconName } from '#lib/ui/icon/icons.ts';

  interface EventFactProps {
    icon: IconName;
    title: string;
    text?: string | Snippet;
    action?: Snippet;
  }
  /** One fact about an event. */
  let { icon, title, text, action }: EventFactProps = $props();
</script>

<div class="event-fact">
  <Icon name={icon} size={20} />
  <p>
    <b>{title}</b>
    {#if typeof text === 'function'}{@render text()}{:else}{text}{/if}
  </p>
  {@render action?.()}
</div>
