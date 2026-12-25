<script lang="ts">
  import { useJoinedCommunities } from '#lib/features/communities/list-communities/useCommunities.svelte.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import type { ComposeTarget } from './compose.svelte.ts';

  type Community = NonNullable<ComposeTarget['community']>;

  let {
    community,
    onEveryone,
    onPick,
  }: { community?: Community; onEveryone: () => void; onPick: (community: Community) => void } = $props();
  const joined = useJoinedCommunities();
</script>

<Icon name="ChevronRight" size={13} aria-label="to" />
<Menu label="Post to" align="start" width={280}>
  {#snippet trigger(props)}
    <button {...props} class="compose-where">
      <span class="truncate">{community?.name ?? 'Everyone'}</span>
      <Icon name="ChevronDown" size={15} />
    </button>
  {/snippet}
  <MenuItem checked={!community} icon={community ? undefined : 'Check'} iconSize={18} onSelect={onEveryone}>
    <span class="menu-lines">
      Everyone <small>Any student can see it</small>
    </span>
  </MenuItem>
  {#each joined.data ?? [] as { community_id: id, community_name: name } (id)}
    <MenuItem
      checked={community?.id === id}
      icon={community?.id === id ? 'Check' : undefined}
      iconSize={18}
      onSelect={() => onPick({ id, name })}
    >
      <span class="menu-lines">
        <span class="truncate">{name}</span> <small>Members of the community</small>
      </span>
    </MenuItem>
  {/each}
</Menu>
