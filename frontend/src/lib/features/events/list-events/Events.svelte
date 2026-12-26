<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { useFacultyLocations } from '#lib/features/people/faculty/useFacultyLocations.svelte.ts';
  import List from './List.svelte';
  import { TABS, type When, SHOW, type Show, address } from './parts.ts';

  const facultyLocationsResult = useFacultyLocations();
  const campuses = $derived(facultyLocationsResult.data ?? []);
  let creating = $state(false);
  const create = () => (creating = true);
  const tab = $derived(page.url.searchParams.get('tab') ?? '');
  const asked = $derived(page.url.searchParams.get('show') ?? '');
  const when = $derived(tab in TABS ? (tab as When) : 'upcoming');
  const show = $derived(asked in SHOW ? (asked as Show) : '');
  const campus = $derived(page.url.searchParams.get('campus') ?? '');
  const go = (change: Partial<{ show: Show; campus: string }>) =>
    goto(address({ when, show, campus, ...change }), { replace: true, reset: false });
</script>

<Page title="Events">
  {#snippet extra()}
    <button type="button" class="button is-small" onclick={create}><Icon name="Plus" size={18} />Create</button>
  {/snippet}{#snippet phoneExtra()}
    <button type="button" class="icon-button" aria-label="Create an event" onclick={create}>
      <Icon name="Plus" size={22} />
    </button>
  {/snippet}
  <nav class="tabs" aria-label="Events">
    {#each Object.keys(TABS) as When[] as other (other)}
      <a
        data-sveltekit-replacestate
        data-sveltekit-noscroll
        href={address({ when: other, show, campus })}
        aria-current={when === other ? 'page' : undefined}
      >
        {TABS[other]}
      </a>
    {/each}
  </nav>
  <div class="event-filters">
    <label class="field">
      Show<select value={show} onchange={(e) => go({ show: e.currentTarget.value as Show })}>
        {#each Object.entries(SHOW) as [value, label] (value)}
          <option {value}>
            {label}
          </option>
        {/each}
      </select>
    </label>
    <label class="field">
      Campus<!-- The key fills in the chosen campus when the list arrives. -->
      {#key campuses.length}
        <select value={campus} onchange={(e) => go({ campus: e.currentTarget.value })}>
          <option value="">All campuses</option>
          {#each campuses as { id, name } (id)}
            <option value={id}>
              {name}
            </option>
          {/each}
        </select>
      {/key}
    </label>
  </div>
  {#key `${when} ${show} ${campus}`}
    <List {when} show={show || undefined} {campus} onCreate={create} />
  {/key}
  {#if creating}
    {#await import('#lib/features/events/save-event/EventForm.svelte') then { default: EventForm }}
      <EventForm onClose={() => (creating = false)} onSaved={({ id }) => goto(`/events/${id}`)} />
    {/await}
  {/if}
</Page>
