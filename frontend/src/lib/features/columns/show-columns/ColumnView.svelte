<script lang="ts">
  import InsightsView from '#lib/features/insights/summary/InsightsView.svelte';
  import PostSkeletons from '#lib/features/posts/view/PostSkeletons.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import { useMyProfile } from '#lib/features/people/my-profile/useMyProfile.svelte.ts';
  import type { Column } from '#lib/features/columns/columns.svelte.ts';
  import ActivityColumn from './ActivityColumn.svelte';
  import ColumnPosts from './ColumnPosts.svelte';
  import { canBeLive } from './columnPosts.ts';
  import { pageOf } from '#lib/features/columns/columnView.ts';

  interface ColumnViewProps {
    column: Column;
    isFirst: boolean;
    isLast: boolean;
    onMove: (step: 1 | -1) => void;
    onLive: () => void;
    onRemove: () => void;
  }
  let { column, isFirst, isLast, onMove, onLive, onRemove }: ColumnViewProps = $props();
  const { kind, value = '', live = false } = $derived(column);
  const [title, href] = $derived(pageOf(column));
  const myProfileResult = useMyProfile();
  const { data: me, isError: meFailed, refetch: loadMe } = $derived(myProfileResult);
  const facultyId = $derived(me?.faculty?.faculty_id ?? 0);
</script>

<section aria-label={title}>
  <header>
    <h2 class="truncate">
      <a {href} class="link">{title}</a>
    </h2>
    <Menu label={`Options for ${title}`}>
      {#snippet trigger(props)}
        <button {...props} class="icon-button" aria-label={`Options for ${title}`}>
          <Icon name="MoreHorizontal" size={20} />
        </button>
      {/snippet}
      {#if !isFirst}
        <MenuItem icon="ArrowLeft" onSelect={() => onMove(-1)}>Move left</MenuItem>
      {/if}
      {#if !isLast}
        <MenuItem icon="ArrowRight" onSelect={() => onMove(1)}>Move right</MenuItem>
      {/if}
      {#if canBeLive(kind)}
        <MenuItem role="menuitemcheckbox" checked={live} icon={live ? 'Check' : 'Clock'} onSelect={onLive}>
          Update by itself
        </MenuItem>
      {/if}
      {#if !isFirst || !isLast || canBeLive(kind)}
        <hr />
      {/if}
      <MenuItem danger icon="X" onSelect={onRemove}>Remove column</MenuItem>
    </Menu>
  </header>
  <div class="board-scroll">
    {#if kind === 'activity'}
      <ActivityColumn />
    {:else if kind === 'insights'}
      <InsightsView />
    {:else if kind === 'faculty' && !facultyId}
      {#if me}
        <Empty title="Your account has no faculty" text="An admin can add it. Send us feedback from the menu." />
      {:else if meFailed}
        <Empty title="Couldn't load this column">
          <button type="button" class="button is-solid" onclick={() => void loadMe()}>Try again</button>
        </Empty>
      {:else}
        <PostSkeletons />
      {/if}
    {:else}
      <ColumnPosts {kind} {value} name={title} {live} {facultyId} {onRemove} />
    {/if}
  </div>
</section>
