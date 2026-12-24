<script lang="ts" module>
  import { goto } from '$app/navigation';
  import { onMount, type Snippet } from 'svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Logo from '#lib/components/ui/Logo.svelte';
  import { useOnline } from '#lib/hooks/useOnline.svelte.ts';
  import PhoneMenu from './PhoneMenu.svelte';

  let firstPage = true;
</script>

<script lang="ts">
  interface PageProps {
    title: string;
    /** The title of the browser tab, when it has to say more. */
    tabTitle?: string;
    /** Shows a Back button. The path is used when there is no earlier page in the app. */
    back?: string;
    /** Sits directly after the title, and in a row of its own on a phone. */
    beside?: Snippet;
    /** Sits at the right of the title. */
    extra?: Snippet;
    /** Replaces the search button at the right of the phone bar. */
    phoneExtra?: Snippet;
    /** The list beside a page. That page names the window and has the h1. In a small window the list is a page of its own. */
    isList?: boolean;
    children: Snippet;
  }
  /** The title above the column on a computer, the top bar on a phone, and the column itself. */
  let { title, tabTitle, back, beside, extra, phoneExtra, isList, children }: PageProps = $props();
  const online = useOnline();
  let phoneTitle: HTMLHeadingElement;
  let columnTitle: HTMLHeadingElement;
  // After a page change the keyboard and the screen reader start at the title. Only one of the two is visible.
  onMount(() => {
    if (isList) return;
    if (!firstPage) (phoneTitle.offsetParent ? phoneTitle : columnTitle).focus({ preventScroll: true });
    firstPage = false;
  });
  const goBack = () => {
    if (window.history.length > 1) history.back();
    else void goto(back ?? '/');
  };
</script>

<svelte:head>
  {#if !isList}
    <title>{title === 'For you' ? 'Sunibgram' : `${tabTitle ?? title}, Sunibgram`}</title>
  {/if}
</svelte:head>

{#snippet backButton()}
  <button type="button" class="icon-button" aria-label="Back" onclick={goBack}>
    <Icon name="ArrowLeft" size={22} />
  </button>
{/snippet}

<header class="top-bar">
  {#if back}
    {@render backButton()}
  {:else}
    <PhoneMenu />
  {/if}
  <h1 bind:this={phoneTitle} tabindex="-1">
    {#if title === 'For you'}
      <Logo size={26} class="mx-auto" />
    {:else}
      {title}
    {/if}
  </h1>
  {#if phoneExtra}
    {@render phoneExtra()}
  {:else}
    <a href="/explore" aria-label="Search" class="icon-button">
      <Icon name="Search" size={22} />
    </a>
  {/if}
</header>
{#if beside}
  <div class="phone-beside">{@render beside()}</div>
{/if}
<header class={['column-head', back && 'has-back']}>
  {#if back}
    {@render backButton()}
  {/if}
  <h1 bind:this={columnTitle} tabindex="-1">
    {title}
  </h1>
  {#if isList}
    <h2>{title}</h2>
  {/if}
  {@render beside?.()}
  {#if extra}
    <div style:display="flex" style:margin-left="auto">{@render extra()}</div>
  {/if}
</header>
<div class="column">
  {#if !online.current && !isList}
    <p role="status" class="offline-note">You are offline. The rest loads when the connection is back.</p>
  {/if}
  {@render children()}
</div>
