<script lang="ts">
  import Page from '#lib/features/navigation/page/Page.svelte';
  import EndlessList from '#lib/ui/list/EndlessList.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { eventGroup } from '#lib/features/events/eventTime.ts';
  import { useArchive } from './useArchive.svelte.ts';
  import { useDebouncedValue } from '#lib/platform/lists/debounced.svelte.ts';
  import { useUserSettings } from '#lib/features/people/settings/useUserSettings.svelte.ts';
  import ArchiveOld from './ArchiveOld.svelte';
  import Loading from './Loading.svelte';
  import Row from './Row.svelte';
  import { ARCHIVE_AFTER } from './archiveOld.ts';

  let search = $state<string>();
  const q = useDebouncedValue(() => search?.trim() ?? '');
  const query = useArchive(() => q.current);
  const userSettingsResult = useUserSettings();
  const { data: settings } = $derived(userSettingsResult);
  let choosing = $state(false);
  const after = $derived(settings?.archive_after_days ?? 0);
</script>

{#snippet searchButton()}<button
    type="button"
    class="icon-button"
    aria-label={search === undefined ? 'Search your archive' : 'Close search'}
    onclick={() => (search = search === undefined ? '' : undefined)}
  >
    {#if search === undefined}
      <Icon name="Search" size={22} />
    {:else}
      <Icon name="X" size={22} />
    {/if}
  </button>{/snippet}

<Page title="Archive" back="/settings" extra={searchButton} phoneExtra={searchButton}>
  {#if search === undefined}
    <p class="archive-note">Only you see these. Restore puts a post back with its old date, likes and replies.</p>
    {#if settings}
      <button type="button" class="setting-row" onclick={() => (choosing = true)}>
        <Icon name="Clock" size={20} />
        <span>
          <b>Archive old posts by itself</b>
          {after ? `After ${ARCHIVE_AFTER.find((c) => c.days === after)?.label}` : 'Off'}
        </span>
        <Icon name="ChevronRight" size={18} />
      </button>
    {/if}
  {:else}
    <label class="search-field" style:margin="12px 20px">
      <Icon name="Search" size={18} />
      <input
        type="search"
        {@attach (field) => field.focus()}
        aria-label="Search your archive"
        placeholder="Search your archive"
        value={search}
        oninput={(e) => (search = e.currentTarget.value)}
      />
    </label>
  {/if}
  <EndlessList {query} id={(post) => post.id} group={(post) => eventGroup(post.created_at, true)}>
    {#snippet row(post)}
      <Row {post} />
    {/snippet}{#snippet loading()}
      <Loading />
    {/snippet}{#snippet empty()}
      {#if q.current}
        <Empty title="No archived posts found" text="Try another word." />
      {:else}
        <Empty title="Nothing archived" text="Posts you archive or that end after 24 hours show here." />
      {/if}
    {/snippet}
  </EndlessList>
  {#if choosing}
    <ArchiveOld now={after} onClose={() => (choosing = false)} />
  {/if}
</Page>
