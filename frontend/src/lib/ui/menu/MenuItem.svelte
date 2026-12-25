<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import type { IconName } from '#lib/ui/icon/icons.ts';
  import { closeMenu } from './Menu.svelte';

  interface Props {
    children: Snippet;
    icon?: IconName;
    iconSize?: number;
    danger?: boolean;
    /** For a choice out of a few, such as the theme. */
    checked?: boolean;
    /** A choice that is on or off by itself. */
    role?: 'menuitemcheckbox';
    keepOpen?: boolean;
    onSelect: () => void;
  }
  let { children, icon, iconSize = 19, danger, checked, role, keepOpen, onSelect }: Props = $props();
  const close = closeMenu();
</script>

<button
  type="button"
  role={role ?? (checked === undefined ? 'menuitem' : 'menuitemradio')}
  aria-checked={checked}
  class={['menu-item', danger && 'is-danger']}
  onclick={() => {
    if (!keepOpen) close();
    onSelect();
  }}
>
  {@render children()}
  {#if icon}<Icon name={icon} size={iconSize} />{/if}
</button>
