<script lang="ts">
  import Icon from '#lib/ui/icon/Icon.svelte';
  import type { IconName } from '#lib/ui/icon/icons.ts';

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
