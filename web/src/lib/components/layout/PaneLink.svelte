<script lang="ts">
  import Icon from '#lib/components/ui/Icon.svelte';
  import type { IconName } from '#lib/components/ui/icons.ts';

  interface PaneLinkProps {
    href: string;
    current: boolean;
    icon: IconName;
    title: string;
    text?: string;
  }
  let { href, current, icon, title, text }: PaneLinkProps = $props();
</script>

<a {href} class="pane-link" aria-current={current ? 'page' : undefined}>
  <span><Icon name={icon} size={20} /></span>
  <span>
    <b class="truncate">{title}</b>
    {text}
  </span>
</a>
