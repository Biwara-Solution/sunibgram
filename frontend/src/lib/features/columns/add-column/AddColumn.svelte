<script lang="ts" module>
  import Icon from '#lib/ui/icon/Icon.svelte';
  import type { IconName } from '#lib/ui/icon/icons.ts';
  import { useFeedLinks } from '#lib/features/feeds/list-feeds/useFeedLinks.svelte.ts';
  import { columnKey, MAX_COLUMNS, type Column } from '#lib/features/columns/columns.svelte.ts';
  import AskProfile from './AskProfile.svelte';
  import AskSearch from './AskSearch.svelte';
  import { pageOf } from '#lib/features/columns/columnView.ts';

  const ICONS: Record<Column['kind'], IconName> = {
    'for-you': 'Home',
    following: 'Users',
    activity: 'Bell',
    faculty: 'GraduationCap',
    feed: 'List',
    search: 'Search',
    profile: 'User',
    saved: 'Bookmark',
    liked: 'Heart',
    insights: 'BarChart3',
  };
</script>

<script lang="ts">
  interface AddColumnProps {
    columns: Column[];
    onAdd: (column: Column) => void;
  }
  let { columns, onAdd }: AddColumnProps = $props();
  let asking = $state<'search' | 'profile'>();
  const feeds = useFeedLinks();
  const choices: Column[] = $derived([
    { kind: 'for-you' },
    { kind: 'following' },
    { kind: 'activity' },
    { kind: 'faculty' },
    // The other two in this list are Following and My faculty.
    ...feeds.current
      .filter(({ key }) => /^\d+$/.test(key))
      .map(({ key, label }): Column => ({ kind: 'feed', value: key, name: label })),
    { kind: 'search' },
    { kind: 'profile' },
    { kind: 'saved' },
    { kind: 'liked' },
    { kind: 'insights' },
  ]);
  const add = (column: Column) => {
    asking = undefined;
    onAdd(column);
  };
</script>

<section aria-label="Add a column" class="board-add">
  <h2>Add a column</h2>
  {#if columns.length >= MAX_COLUMNS}
    <p>Remove a column to add another.</p>
  {:else}
    {#each choices.filter((choice) => !columns.some((column) => columnKey(column) === columnKey(choice))) as choice (columnKey(choice))}
      <button
        type="button"
        onclick={() =>
          choice.kind === 'search' || choice.kind === 'profile' ? (asking = choice.kind) : add(choice)}
      >
        <Icon name={ICONS[choice.kind]} size={19} />
        <span class="truncate">
          {choice.kind === 'search' ? 'A search' : choice.kind === 'profile' ? 'A profile' : pageOf(choice)[0]}
        </span>
      </button>
    {/each}
  {/if}
  {#if asking === 'search'}
    <AskSearch onAdd={add} onClose={() => (asking = undefined)} />
  {/if}
  {#if asking === 'profile'}
    <AskProfile onAdd={add} onClose={() => (asking = undefined)} />
  {/if}
</section>
