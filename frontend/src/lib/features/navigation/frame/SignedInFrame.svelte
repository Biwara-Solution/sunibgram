<script lang="ts">
  import { page } from '$app/state';
  import { onMount, type Snippet } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { useLiveEvents } from '#lib/features/messages/live/useLiveEvents.svelte.ts';
  import { useMyProfile } from '#lib/features/people/my-profile/useMyProfile.svelte.ts';
  import { compose } from '#lib/features/posts/create-post/compose.svelte.ts';
  import BottomBar from './BottomBar.svelte';
  import RightPanel from './RightPanel.svelte';
  import Sidebar from './Sidebar.svelte';

  /** Everything around the pages of someone who is logged in. */
  let { children }: { children: Snippet } = $props();

  /** These pages need the space of the right column themselves. */
  const WIDE = ['/bookmarks', '/settings', '/messages'];
  const path = $derived(page.url.pathname);
  const wide = $derived(WIDE.some((p) => path === p || path.startsWith(`${p}/`)));
  const columns = $derived(path === '/columns');
  // Its lists are not loaded while the window is too narrow to show them.
  const fits = new MediaQuery('(min-width: 1160px)');

  useLiveEvents();
  const profile = useMyProfile();

  // The code of the window for a new post comes after the page, so it is there before the first tap.
  const loadComposer = () => import('#lib/features/posts/create-post/Composer.svelte');
  onMount(() => void loadComposer().catch(() => {}));
</script>

{#if profile.data?.onboarding_completed === false}
  <!-- A new account follows a few people before the app opens. -->
  {#await import('#lib/features/people/onboarding/FindPeople.svelte') then { default: FindPeople }}
    <FindPeople />
  {/await}
{:else}
  {#if compose.target}
    {#await loadComposer() then { default: Composer }}
      <Composer />
    {/await}
  {/if}
  <a href="#main" class="skip-link">Skip to content</a>
  <div class={['shell', columns && 'is-columns']}>
    <Sidebar />
    <div class="shell-main">
      <main id="main" class={['app-main', wide && 'is-wide']}>
        {@render children()}
      </main>
      {#if !wide && !columns && fits.current}
        <RightPanel />
      {/if}
    </div>
  </div>
  <BottomBar />
{/if}
