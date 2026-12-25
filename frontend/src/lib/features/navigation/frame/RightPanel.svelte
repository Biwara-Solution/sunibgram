<script lang="ts" module>
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import EventRow from '#lib/features/events/EventRow.svelte';
  import AuthorCard from '#lib/features/people/show-profile/AuthorCard.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { useNextEvents } from '#lib/features/events/list-events/useEvents.svelte.ts';
  import { parseTime } from '#lib/platform/time/time.ts';
  import PeopleYouMayKnow from '#lib/features/explore/suggest-people/PeopleYouMayKnow.svelte';

  const WEEK_MS = 7 * 24 * 60 * 60 * 1000;

  const LINKS = [
    { label: 'About', href: '/about' },
    { label: 'How the feed works', href: '/about/algorithm' },
    { label: 'Privacy', href: '/about/privacy' },
    { label: 'Terms', href: '/about/terms' },
  ];
</script>

<script lang="ts">
  const postId = $derived(Number(/^\/thread\/(\d+)/.exec(page.url.pathname)?.[1]));
  // The search page has its own field and shows the same people.
  const isSearch = $derived(page.url.pathname === '/explore');
  const nextEventsResult = useNextEvents();
  const { data: events = [] } = $derived(nextEventsResult);
  const openedAt = Date.now();
  const thisWeek = $derived(events.filter((e) => parseTime(e.start_time.slice(0, 16)).getTime() < openedAt + WEEK_MS));
</script>

<aside class="right-panel" aria-label="People and events">
  {#if !isSearch}
    <form
      role="search"
      onsubmit={(e) => {
        e.preventDefault();
        const q = String(new FormData(e.currentTarget).get('q')).trim();
        void goto(q ? `/explore?q=${encodeURIComponent(q)}` : '/explore');
      }}
    >
      <label class="search-field">
        <Icon name="Search" size={19} />
        <input name="q" aria-label="Search Sunibgram" placeholder="Search" autocomplete="off" />
      </label>
    </form>
  {/if}
  {#if postId > 0}
    {#key postId}
      <AuthorCard {postId} />
    {/key}
  {/if}
  {#if !isSearch}
    <PeopleYouMayKnow />
  {/if}
  {#if thisWeek.length > 0}
    <section>
      <h2>On campus this week</h2>
      {#each thisWeek as event (event.id)}
        <EventRow {event} href={`/events/${event.id}`} />
      {/each}
    </section>
  {/if}
  <p style:margin-top="26px" style:color="var(--ter)" style:font-size="12.5px" style:line-height="19px" class="panel-links">
    {#each LINKS as link, i (link.href)}
      <span><a href={link.href} class="link">{link.label}</a>{#if i < LINKS.length - 1},{/if}</span>
    {/each}
  </p>
</aside>
