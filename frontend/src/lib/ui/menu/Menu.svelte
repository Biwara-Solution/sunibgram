<script lang="ts" module>
  import { createContext } from 'svelte';

  export const [closeMenu, setCloseMenu] = createContext<() => void>();
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  interface Props {
    label: string;
    /** Gets the props of the button that opens the menu. */
    trigger: Snippet<[HTMLButtonAttributes]>;
    children: Snippet;
    align?: 'start' | 'end';
    width?: number;
    class?: string;
    style?: string;
    onClose?: () => void;
  }
  /** Opens on click or Enter, moves with the arrow keys, closes with Escape or a click outside. */
  let { label, trigger, children, align = 'end', width, class: className, style = '', onClose }: Props = $props();

  const buttonId = $props.id();
  let open = $state(false);
  let root: HTMLDivElement;
  let list = $state<HTMLDivElement>();

  function close(backToButton = true) {
    open = false;
    onClose?.();
    if (backToButton) document.getElementById(buttonId)?.focus({ preventScroll: true });
  }
  setCloseMenu(close);

  // The menu is a popover, so nothing around the button can cut it off.
  $effect(() => {
    const menu = list;
    // A new label means other items, such as a submenu, so the focus goes to the first one again.
    void label;
    if (!menu) return;
    if (!menu.matches(':popover-open')) menu.showPopover();
    const button = root.getBoundingClientRect();
    const { offsetWidth: w, offsetHeight: h } = menu;
    const below = button.bottom + 4;
    const left = align === 'end' ? button.right - w : button.left;
    menu.style.left = `${Math.max(8, Math.min(left, window.innerWidth - w - 8))}px`;
    menu.style.top = `${Math.max(8, below + h + 8 > window.innerHeight ? button.top - h - 4 : below)}px`;
    menu.querySelector<HTMLElement>('[role^=menuitem]')?.focus({ preventScroll: true });
  });

  $effect(() => {
    if (!open) return;
    const outside = (e: PointerEvent) => {
      if (!root.contains(e.target as Node)) close(false);
    };
    // Only a part of the page that has the button in it moves the menu away from it.
    const moved = (e: Event) => {
      if (e.type === 'resize' || (e.target as Node).contains(root)) close(!!list?.contains(document.activeElement));
    };
    document.addEventListener('pointerdown', outside);
    window.addEventListener('scroll', moved, true);
    window.addEventListener('resize', moved);
    return () => {
      document.removeEventListener('pointerdown', outside);
      window.removeEventListener('scroll', moved, true);
      window.removeEventListener('resize', moved);
    };
  });

  function onkeydown(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      close();
      return;
    }
    if (e.key === 'Tab') {
      close();
      return;
    }
    const items = [...(list?.querySelectorAll<HTMLElement>('[role^=menuitem]') ?? [])];
    const at = items.indexOf(document.activeElement as HTMLElement);
    const next = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: -1 }[e.key];
    if (next === undefined) return;
    e.preventDefault();
    items.at(next % items.length)?.focus();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div bind:this={root} class={className} style="position: relative; {style}" {onkeydown}>
  {@render trigger({
    id: buttonId,
    type: 'button',
    'aria-haspopup': 'menu',
    'aria-expanded': open,
    onclick: () => (open ? close() : (open = true)),
  })}
  {#if open}
    <div bind:this={list} popover="manual" role="menu" aria-label={label} class="menu" style:width={width && `${width}px`}>
      {@render children()}
    </div>
  {/if}
</div>
