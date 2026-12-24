<script lang="ts">
  import { toast } from 'svelte-sonner';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { useJoin } from '#lib/features/communities/join/useJoin.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { photoSizes } from '#lib/platform/photos/photo.ts';
  import type { Community } from '#lib/features/communities/community.ts';
  import { compose } from '#lib/features/posts/create-post/compose.svelte.ts';
  import { shortCount } from '#lib/ui/text/numbers.ts';
  import Leave from '#lib/features/communities/join/Leave.svelte';

  let { community }: { community: Community } = $props();
  const {
    community_id: id,
    name,
    description,
    category_name,
    visibility,
    banner_url,
    member_count,
    role,
  } = $derived(community);
  const isPrivate = $derived(visibility === 'PRIVATE');
  const join = useJoin(
    () => id,
    () => isPrivate,
    () => community.is_requested,
  );
  let opened = $state<'edit' | 'leave'>();
  const members = $derived(`${shortCount(member_count)} ${member_count === 1 ? 'member' : 'members'}`);
</script>

<section>
  {#if banner_url}
    <img
      src={banner_url}
      srcset={photoSizes(banner_url)}
      sizes="(max-width: 639px) 100vw, 620px"
      alt=""
      width={640}
      height={132}
      fetchpriority="high"
      class="community-banner"
    />
  {/if}
  <div class="community-head">
    <h2>{name}</h2>
    <p>
      {#if isPrivate}
        <Icon name="Lock" size={14} />
      {/if}
      <span>
        {[category_name, isPrivate ? 'private' : 'public'].filter(Boolean).join(', ')}.
        {#if isPrivate && !role}
          {members}
        {:else}
          <a href={`/communities/${id}/members`} class="link">
            {members}
          </a>
        {/if}
      </span>
    </p>
    {#if description}
      <p class="profile-bio">{description}</p>
    {/if}
    <div class="profile-buttons">
      {#if role}
        <button
          type="button"
          class="button is-solid"
          onclick={() => compose.open({ community: { id: id, name: name } })}
        >
          Post here
        </button>
        {#if role === 'ADMIN'}
          <button type="button" class="button" onclick={() => (opened = 'edit')}> Edit community</button>
        {:else}
          <button type="button" class="button" aria-label={`Joined. Leave ${name}?`} onclick={() => (opened = 'leave')}>
            Joined
          </button>
        {/if}
      {:else}
        <button
          type="button"
          class={community.is_requested ? 'button' : 'button is-solid'}
          {...offWhile(join.isPending)}
          onclick={() => join.mutate()}
        >
          {community.is_requested ? 'Requested. Cancel?' : isPrivate ? 'Ask to join' : 'Join community'}
        </button>
      {/if}
    </div>
  </div>
  {#if opened === 'edit'}
    {#await import('#lib/features/communities/save-community/CommunityForm.svelte') then { default: CommunityForm }}
      <CommunityForm {community} onClose={() => (opened = undefined)} onSaved={() => toast('Community saved')} />
    {/await}
  {/if}
  {#if opened === 'leave'}
    <Leave {community} onClose={() => (opened = undefined)} />
  {/if}
</section>
