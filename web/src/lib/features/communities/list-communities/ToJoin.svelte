<script lang="ts">
  import { goto } from '$app/navigation';
  import CommunityRow from '#lib/features/communities/CommunityRow.svelte';
  import EndlessList from '#lib/ui/list/EndlessList.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import { useCategories } from '#lib/features/communities/save-community/useCategories.svelte.ts';
  import { useCommunitiesToJoin, useJoinedCommunities } from './useCommunities.svelte.ts';

  let { category, onCreate }: { category: string; onCreate: () => void } = $props();
  const categoryList = useCategories();
  const categories = $derived(categoryList.data ?? []);
  const query = useCommunitiesToJoin(() => category);
  const joinedQuery = useJoinedCommunities();
  const joined = $derived(joinedQuery.data);
  const name = $derived(categories.find((c) => c.id === category)?.name);
  const isIn = $derived(!!joined?.some((c) => !category || c.category === name));
  const choose = (id: string) =>
    goto(id ? `/communities?category=${id}` : '/communities', { replace: true, reset: false });
</script>

<section>
  <header class="search-title">
    <h2>You could join</h2>
    <Menu label="Category" width={220}>
      {#snippet trigger(props)}
        <button {...props} class="button is-plain is-small">
          {name ?? 'All categories'}
          <Icon name="ChevronDown" size={16} />
        </button>
      {/snippet}
      {#each [{ id: '', name: 'All categories' }, ...categories] as { id, name: label } (id)}
        <MenuItem
          checked={id === category}
          icon={id === category ? 'Check' : undefined}
          iconSize={18}
          onSelect={() => choose(id)}
        >
          {label}
        </MenuItem>
      {/each}
    </Menu>
  </header>
  <EndlessList {query} id={(c) => c.community_id}>
    {#snippet row(c)}
      <CommunityRow community={c} />
    {/snippet}{#snippet empty()}
      <Empty
        title={isIn ? 'You joined them all' : name ? `No communities in ${name}` : 'No communities yet'}
        text={isIn ? 'Missing one? Start it yourself.' : 'Nobody has started one yet.'}
      >
        <button type="button" class="button is-solid" onclick={onCreate}>Create one</button>
      </Empty>
    {/snippet}
  </EndlessList>
</section>
