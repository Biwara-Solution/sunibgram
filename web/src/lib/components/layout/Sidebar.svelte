<script lang="ts">
  import NewFeedButton from '#lib/components/feed/NewFeedButton.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Logo from '#lib/components/ui/Logo.svelte';
  import { useFeedLinks } from '#lib/hooks/useFeeds.svelte.ts';
  import { compose } from '#lib/stores/compose.svelte.ts';
  import MainMenu from './MainMenu.svelte';
  import NavLink from './NavLink.svelte';
  import { MAIN_NAV, OWN_POSTS } from './navItems.ts';

  /** Following, My faculty and five more. */
  const FIRST = 7;
  const feeds = useFeedLinks();
  let all = $state(false);
  const shown = $derived(all ? feeds.current : feeds.current.slice(0, FIRST));
</script>

<nav aria-label="Main" class="side">
  <div class="side-top">
    <a href="/" aria-label="Sunibgram, home" class="side-logo">
      <Logo />
    </a>
    <MainMenu />
  </div>
  {#each MAIN_NAV as item (item.href)}
    <NavLink {item} size={21} class="side-item" showLabel />
  {/each}
  <div class="side-feeds">
    <h2>Your feeds</h2>
    <NewFeedButton />
  </div>
  {#each shown as item (item.href)}
    <NavLink {item} size={21} class="side-item is-feed is-wide" showLabel />
  {/each}
  {#if feeds.current.length > FIRST}
    <button type="button" class="side-item is-more is-wide" aria-expanded={all} onclick={() => (all = !all)}>
      {all ? 'Show less' : 'Show more'}
    </button>
  {/if}
  {#each OWN_POSTS as item (item.href)}
    <NavLink {item} size={21} class="side-item is-feed" showLabel />
  {/each}
  <button
    type="button"
    class="button is-solid side-new"
    aria-label="New post"
    onclick={() => compose.open()}
  >
    <Icon name="Plus" size={20} />
    <span class="side-label">New post</span>
  </button>
</nav>
