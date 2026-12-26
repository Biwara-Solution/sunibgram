<script lang="ts" module>
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Communities from './Communities.svelte';
  import Events from './Events.svelte';
  import People from './People.svelte';
  import Posts from './Posts.svelte';
  import SearchField from './SearchField.svelte';
  import SearchFilters from './SearchFilters.svelte';
  import SearchStart from './SearchStart.svelte';
  import Top from './Top.svelte';
  import { DAYS } from './searchFilters.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import { copyLink } from '#lib/ui/link/copyLink.ts';
  import { cleanTopic } from '#lib/features/feeds/feedText.ts';
  import type { PostFilters } from './api.ts';
  import { MAX_TOPIC, MIN_TOPIC } from '#lib/features/feeds/feed.ts';
  import ActiveFilters from './ActiveFilters.svelte';

  const TABS = { top: 'Top', newest: 'Newest', people: 'People', communities: 'Communities', events: 'Events' };
  type Tab = keyof typeof TABS;

  function searchUrl(q: string, tab: Tab = 'top', filters: PostFilters = {}) {
    if (!q) return '/explore';
     
    const params = new URLSearchParams({ q });
    if (tab !== 'top') params.set('tab', tab);
    for (const [name, value] of Object.entries(filters)) if (value) params.set(name, value);
    return `/explore?${params}`;
  }
</script>

<script lang="ts">
  let choosing = $state(false);
  let making = $state(false);
  const q = $derived((page.url.searchParams.get('q') ?? '').trim());
  const asked = $derived(page.url.searchParams.get('tab') ?? '');
  const tab = $derived(asked in TABS ? (asked as Tab) : 'top');
  const showsPosts = $derived(q !== '' && (tab === 'top' || tab === 'newest'));
  const filters = $derived.by(() => {
    const found: PostFilters = {};
    const [faculty, days, from] = ['faculty', 'days', 'from'].map((name) => page.url.searchParams.get(name));
    if (faculty && /^\d+$/.test(faculty)) found.faculty = faculty;
    if (days && days in DAYS) found.days = days;
    if (from) found.from = from;
    return found;
  });
  const isFiltered = $derived(Object.keys(filters).length > 0);
  const setFilters = (next: PostFilters) => {
    choosing = false;
    void goto(searchUrl(q, tab, next), { replace: true });
  };
  const topic = $derived(cleanTopic(q));
</script>

{#snippet filterButton()}{#if showsPosts}
    <button type="button" class="icon-button" aria-label="Filters" onclick={() => (choosing = true)}>
      <Icon name="Filter" size={20} />
    </button>
  {/if}{/snippet}

{#snippet menu(withFilters: boolean)}
  {#if q}
    <Menu label="Search options" width={270}>
      {#snippet trigger(props)}
        <button {...props} class="icon-button" aria-label="Search options">
          <Icon name="MoreHorizontal" size={22} />
        </button>
      {/snippet}
      {#if withFilters && showsPosts}
        <MenuItem icon="Filter" onSelect={() => (choosing = true)}>Filters</MenuItem>
      {/if}
      {#if topic.length >= MIN_TOPIC && topic.length <= MAX_TOPIC}
        <MenuItem icon="Plus" onSelect={() => (making = true)}>Make a feed from this</MenuItem>
      {/if}
      <MenuItem icon="Link2" onSelect={() => copyLink(searchUrl(q, tab, filters))}>Copy link</MenuItem>
    </Menu>
  {/if}
{/snippet}

<Page title="Search">
  {#snippet extra()}
    {@render filterButton()}
    {@render menu(false)}
  {/snippet}
  <!-- The phone bar has room for one button. -->
  {#snippet phoneExtra()}
    {#if q}
      {@render menu(true)}
    {:else}
      <span></span>
    {/if}
  {/snippet}
  <SearchField {q} onSearch={(words) => void goto(searchUrl(words))}>
    {#if q}
      <nav class="tabs" aria-label={`Results for ${q}`}>
        {#each Object.keys(TABS) as Tab[] as id (id)}
          <a
            data-sveltekit-replacestate
            data-sveltekit-reset="false"
            href={searchUrl(q, id, id === 'top' || id === 'newest' ? filters : {})}
            aria-current={tab === id ? 'page' : undefined}
          >
            {TABS[id]}
          </a>
        {/each}
      </nav>
      {#if showsPosts && isFiltered}
        <ActiveFilters {filters} onClear={() => setFilters({})} />
      {/if}
      {#if tab === 'top'}
        {#if isFiltered}
          {#key q}
            <Posts sort="top" {q} {filters} />
          {/key}
        {:else}
          {#key q}
            <Top {q} />
          {/key}
        {/if}
      {/if}
      {#if tab === 'newest'}
        {#key q}
          <Posts sort="latest" {q} {filters} />
        {/key}
      {/if}
      {#if tab === 'people'}
        {#key q}
          <People {q} />
        {/key}
      {/if}
      {#if tab === 'communities'}
        {#key q}
          <Communities {q} />
        {/key}
      {/if}
      {#if tab === 'events'}
        {#key q}
          <Events {q} />
        {/key}
      {/if}
    {:else}
      <SearchStart />
    {/if}
  </SearchField>
  {#if making}
    {#await import('#lib/features/feeds/save-feed/FeedForm.svelte') then { default: FeedForm }}
      <FeedForm {topic} onClose={() => (making = false)} />
    {/await}
  {/if}
  {#if choosing}
    <SearchFilters {filters} onChange={setFilters} onClose={() => (choosing = false)} />
  {/if}
</Page>
