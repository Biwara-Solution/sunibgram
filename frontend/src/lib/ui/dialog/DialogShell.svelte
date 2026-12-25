<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { onMount, type Snippet } from 'svelte';

  interface Props {
    labelledBy?: string;
    label?: string;
    class?: string;
    width?: number;
    onClose: () => void;
    children: Snippet;
  }
  /**
   * The browser's own dialog: it keeps the keyboard inside, closes on Escape and gives focus back.
   * Render it only while it is open.
   */
  let { labelledBy, label, class: className = 'dialog', width, onClose, children }: Props = $props();

  let dialog: HTMLDialogElement;
  let pressedOutside = false;

  // A photo covers the whole screen, so Back closes it and stays on the page.
  let covers = $state(false);
  $effect(() => {
    if (covers && !page.state.viewer) onClose();
  });
  onMount(() => {
    if (className !== 'viewer') return;
    void goto('', { shallow: true, reset: false, state: { ...page.state, viewer: true } }).then(() => (covers = true));
    return () => {
      if (page.state.viewer) history.back();
    };
  });

  onMount(() => {
    const opener = document.activeElement;
    // Outside the page, so nothing around the button hides it or changes its look.
    document.body.append(dialog);
    dialog.showModal();
    // The browser picks the first button.
    dialog.querySelector<HTMLElement>('[data-autofocus]')?.focus();
    return () => {
      dialog.close();
      // eslint-disable-next-line svelte/no-dom-manipulating -- it was moved out of its place above
      dialog.remove();
      requestAnimationFrame(() => {
        if (document.activeElement === document.body && opener instanceof HTMLElement) opener.focus({ preventScroll: true });
      });
    };
  });
</script>

<dialog
  bind:this={dialog}
  class={className}
  aria-labelledby={labelledBy}
  aria-label={label}
  style:max-width={width && `${width}px`}
  oncancel={(e) => {
    // A file field inside a dialog sends cancel as well.
    if (e.target !== e.currentTarget) return;
    e.preventDefault();
    onClose();
  }}
  onpointerdown={(e) => (pressedOutside = e.target === e.currentTarget)}
  onclick={(e) => {
    if (e.target === e.currentTarget && pressedOutside) onClose();
  }}
>
  {@render children()}
</dialog>
