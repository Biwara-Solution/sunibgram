<script lang="ts">
  import { page } from '$app/state';
  import NewFeedButton from '#lib/components/feed/NewFeedButton.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Logo from '#lib/components/ui/Logo.svelte';
  import { useFeedLinks } from '#lib/hooks/useFeeds.svelte.ts';
  import { compose } from '#lib/stores/compose.svelte.ts';
  import MainMenu from './MainMenu.svelte';
  import NavLink from './NavLink.svelte';
  import { isCurrent, LIKED, MAIN_NAV, OWN_POSTS, SAVED } from './navItems.ts';

  const feeds = useFeedLinks();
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
  {#each [SAVED, LIKED] as item (item.href)}
    <NavLink {item} size={21} class="side-item is-narrow" />
  {/each}
  <div class="side-feeds">
    <h2>Your feeds</h2>
    <NewFeedButton />
  </div>
  {#each [...feeds.current, ...OWN_POSTS] as feed (feed.href)}
    <a
      href={feed.href}
      aria-current={isCurrent(page.url.pathname, feed.href) ? 'page' : undefined}
      class="side-item is-feed side-label"
    >
      <span class="truncate">{feed.label}</span>
    </a>
  {/each}
  <button
    type="button"
    class="button is-solid"
    aria-label="New post"
    onclick={() => compose.open()}
    style:flex="none"
    style:margin-top="auto"
  >
    <Icon name="Plus" size={20} />
    <span class="side-label">New post</span>
  </button>
</nav>
