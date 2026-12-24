<script lang="ts" module>
  import { onMount, type Snippet } from 'svelte';

  let firstPage = true;
</script>

<script lang="ts">
  interface HeadProps {
    title: string;
    /** Under the title. */
    text?: string;
    /** Beside the title, for example a status. */
    label?: Snippet;
    /** The list this page belongs to. */
    parent?: { href: string; label: string };
    children?: Snippet;
  }
  let { title, text, label, parent, children }: HeadProps = $props();
  let heading = $state<HTMLHeadingElement>();
  // After a page change the keyboard and the screen reader start at the title.
  onMount(() => {
    if (!firstPage) heading?.focus({ preventScroll: true });
    firstPage = false;
  });
</script>

<svelte:head>
  <title>{title}, Sunibgram admin</title>
</svelte:head>

<header class="adm-head">
  <div>
    {#if parent}
      <nav aria-label="Where you are">
        <a href={parent.href}>{parent.label}</a> / {title}
      </nav>
    {/if}
    <!-- Focus goes here after a page change, from code only. -->
    <h1 bind:this={heading} tabindex="-1">{title}{@render label?.()}</h1>
    {#if text}
      <p>{text}</p>
    {/if}
  </div>
  {@render children?.()}
</header>
