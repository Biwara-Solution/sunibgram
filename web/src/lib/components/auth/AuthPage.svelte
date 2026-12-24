<script lang="ts">
  import { untrack, type Snippet } from 'svelte';
  import Logo from '#lib/components/ui/Logo.svelte';

  interface AuthPageProps {
    title: string;
    text: string | Snippet;
    /** Sits at the end of the top bar: how far someone is. */
    step?: string;
    children: Snippet;
  }
  /** The frame around everything before the app itself: logging in, joining, the first people to follow. */
  let { title, text, step, children }: AuthPageProps = $props();
  let heading: HTMLHeadingElement;
  let shown = untrack(() => title);
  // The next step begins at its title, unless a field already has the cursor.
  $effect(() => {
    if (shown === title) return;
    shown = title;
    window.scrollTo(0, 0);
    if (document.activeElement === document.body) heading.focus();
  });
</script>

<div class="auth-page">
  <header>
    <a href="/about">
      <Logo size={28} />
      <span aria-hidden="true">Sunibgram</span>
    </a>
    {#if step}
      <span>{step}</span>
    {/if}
  </header>
  <main>
    <h1 bind:this={heading} tabindex="-1">
      {title}
    </h1>
    <p>{#if typeof text === 'string'}{text}{:else}{@render text()}{/if}</p>
    {@render children()}
  </main>
</div>
