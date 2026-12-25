<script lang="ts">
  import '@fontsource-variable/dm-sans';
  import '../styles/app.css';
  import { afterNavigate, beforeNavigate } from '$app/navigation';
  import { page } from '$app/state';
  import { QueryClient, QueryClientProvider } from '@tanstack/svelte-query';
  import type { Snippet } from 'svelte';
  import { Toaster } from 'svelte-sonner';
  import { retryDelay, shouldRetry } from '#lib/platform/api/retry.ts';
  import ThemeSync from '#lib/features/people/settings/ThemeSync.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';

  let { children }: { children: Snippet } = $props();

  const queryClient = new QueryClient({
    defaultOptions: {
      queries: {
        retry: shouldRetry,
        retryDelay,
        // The default tells a page only about what it has read before. Something it reads later stays empty
        // for good when it came earlier, as on a page that waits for two answers.
        notifyOnChangeProps: 'all',
      },
      // Without internet a save fails at once and says so. The default waits in silence.
      mutations: { networkMode: 'always' },
    },
  });

  // A line at the top answers the tap at once, while the code of the next page loads.
  beforeNavigate(({ type, to }) => {
    const leaving = type !== 'popstate' && !!to && to.url.pathname !== page.url.pathname;
    document.documentElement.toggleAttribute('data-going', leaving);
  });
  afterNavigate(() => document.documentElement.removeAttribute('data-going'));

  /** The colours of the page, the other way round. */
  const TOAST_LOOK =
    '--normal-bg: var(--text); --normal-text: var(--bg); --normal-border: var(--text); --border-radius: 8px; font-family: inherit';
  /** In the admin a message is one more box at the bottom right. */
  const ADMIN_TOAST_LOOK =
    '--normal-bg: var(--raise); --normal-text: var(--text); --normal-border: var(--line); --border-radius: 6px; font-family: inherit';
  const isAdmin = $derived(page.url.pathname.startsWith('/admin'));
</script>

<svelte:head>
  <title>Sunibgram</title>
  <!-- The pages of /about bring their own. -->
  {#if !page.url.pathname.startsWith('/about')}<meta name="description" content="Where BINUS students talk." />{/if}
</svelte:head>

<QueryClientProvider client={queryClient}>
  <ThemeSync />
  {@render children()}
  <Toaster
    position={isAdmin ? 'bottom-right' : 'bottom-center'}
    duration={isAdmin ? 5000 : undefined}
    mobileOffset={isAdmin ? undefined : { bottom: 'calc(72px + env(safe-area-inset-bottom))' }}
    style={isAdmin ? ADMIN_TOAST_LOOK : TOAST_LOOK}
  >
    {#snippet errorIcon()}<Icon name="AlertTriangle" size={18} />{/snippet}
  </Toaster>
</QueryClientProvider>
