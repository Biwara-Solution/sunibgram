<script lang="ts">
  import { untrack, type Snippet } from 'svelte';
  import Logo from '#lib/ui/icon/Logo.svelte';

  interface AuthPageProps {
    title: string;
    text: string | Snippet;
    /** Above the title: the names of all steps, and the number of the one someone is in. */
    steps?: string[];
    step?: number;
    /** Beside the form, on a wide screen: the picture for people who are not in yet. */
    withPicture?: boolean;
    children: Snippet;
  }
  /** The frame around everything before the app itself: logging in, joining, the first people to follow. */
  let { title, text, steps, step = 1, withPicture, children }: AuthPageProps = $props();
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

{#snippet home()}
  <a href="/about">
    <Logo size={28} />
    <span aria-hidden="true">Sunibgram</span>
  </a>
{/snippet}

<div class={['auth-page', withPicture && 'has-picture']}>
  {#if withPicture}
    <div class="auth-picture">
      {@render home()}
      <p>Your campus, in one feed.</p>
    </div>
  {/if}
  <header>
    {@render home()}
  </header>
  <main>
    {#if steps}
      <ol class="auth-steps" aria-label="Steps">
        {#each steps as name, i (name)}
          <li class={{ 'is-reached': i < step }} aria-current={i + 1 === step ? 'step' : undefined}>{name}</li>
        {/each}
      </ol>
    {/if}
    <h1 bind:this={heading} tabindex="-1">
      {title}
    </h1>
    <p>{#if typeof text === 'string'}{text}{:else}{@render text()}{/if}</p>
    {@render children()}
  </main>
</div>
