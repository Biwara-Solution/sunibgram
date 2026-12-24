<script lang="ts">
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { useJoin } from '#lib/features/communities/join/useJoin.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import type { FoundCommunity } from '#lib/features/explore/found.ts';

  let { community }: { community: FoundCommunity } = $props();
  const {
    community_id,
    community_name: name,
    description,
    category,
    is_private,
    is_join,
    is_requested,
    banner_url,
  } = $derived(community);
  const join = useJoin(
    () => community_id,
    () => is_private,
    () => is_requested,
  );
  const href = $derived(`/communities/${community_id}`);
  const label = $derived(is_requested ? 'Requested. Cancel?' : is_private ? 'Ask to join' : 'Join');
</script>

<div class="community-row">
  <Avatar username={name} avatarUrl={banner_url} size={48} class="is-square" />
  <div>
    <a {href} class="link">
      {name}
    </a>
    {#if description}
      <p class="is-two-lines">{description}</p>
    {/if}
    <p>
      {#if is_private}
        <Icon name="Lock" size={13} />
      {/if}
      {[category, is_private ? 'private' : 'public'].filter(Boolean).join(', ')}
    </p>
  </div>
  {#if is_join}
    <a {href} class="button is-small" aria-label={`Open ${name}`}> Open</a>
  {:else}
    <button
      type="button"
      class={is_private ? 'button is-small' : 'button is-solid is-small'}
      aria-label={`${label}, ${name}`}
      {...offWhile(join.isPending)}
      onclick={() => join.mutate()}
    >
      {label}
    </button>
  {/if}
</div>
