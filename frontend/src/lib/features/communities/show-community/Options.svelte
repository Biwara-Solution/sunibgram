<script lang="ts">
  import { goto } from '$app/navigation';
  import { toast } from 'svelte-sonner';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import { copyLink } from '#lib/ui/link/copyLink.ts';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useJoinedCommunities } from '#lib/features/communities/list-communities/useCommunities.svelte.ts';
  import { useDeleteCommunity } from '#lib/features/communities/delete-community/useDeleteCommunity.svelte.ts';
  import { useKeepOnTop } from '#lib/features/communities/keep-on-top/useKeepOnTop.svelte.ts';
  import type { Community } from '#lib/features/communities/community.ts';
  import Leave from '#lib/features/communities/join/Leave.svelte';

  let { community }: { community: Community } = $props();
  const { community_id: id, name, role } = $derived(community);
  let asking = $state<'leave' | 'delete'>();
  const keep = useKeepOnTop(() => id);
  const remove = useDeleteCommunity(() => id);
  const joined = useJoinedCommunities();
  const isOnTop = $derived(!!joined.data?.find((c) => c.community_id === id)?.is_pinned);
  const close = () => (asking = undefined);
</script>

<Menu label="Community options">
  {#snippet trigger(props)}
    <button {...props} class="icon-button" aria-label="Community options">
      <Icon name="MoreHorizontal" size={22} />
    </button>
  {/snippet}
  {#if role}
    <MenuItem icon={isOnTop ? 'PinOff' : 'Pin'} onSelect={() => keep.mutate(!isOnTop)}>
      {isOnTop ? 'Take off the top' : 'Keep on top of my list'}
    </MenuItem>
  {/if}
  <MenuItem icon="Link2" onSelect={() => copyLink(`/communities/${id}`)}>Copy link</MenuItem>
  {#if role}
    <hr />
    <!-- The last person cannot leave a community empty, only delete it. -->
    {#if role !== 'ADMIN' || community.member_count > 1}
      <MenuItem danger icon="LogOut" onSelect={() => (asking = 'leave')}>Leave community</MenuItem>
    {/if}
    {#if role === 'ADMIN'}
      <MenuItem danger icon="Trash2" onSelect={() => (asking = 'delete')}>Delete community</MenuItem>
    {/if}
  {/if}
</Menu>
{#if asking === 'leave'}
  <Leave {community} onClose={close} />
{/if}
{#if asking === 'delete'}
  <Ask
    danger
    title={`Delete ${name}?`}
    text="All posts and events in it are deleted for everyone. You cannot undo this."
    ok="Delete community"
    typeToConfirm={name}
    busy={remove.isPending}
    error={remove.isError ? errorText(remove.error, "Couldn't delete it. Try again.") : undefined}
    onOk={() =>
      remove.mutate(undefined, {
        onSuccess: () => {
          toast('Community deleted');
          void goto('/communities', { replace: true });
        },
      })}
    onClose={close}
  />
{/if}
