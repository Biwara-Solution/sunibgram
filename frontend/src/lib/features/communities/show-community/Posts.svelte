<script lang="ts">
  import PostList from '#lib/features/posts/list/PostList.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useCommunityPosts } from './useCommunity.svelte.ts';
  import type { Community, CommunitySort } from '#lib/features/communities/community.ts';
  import { compose } from '#lib/features/posts/create-post/compose.svelte.ts';

  let { community, sort }: { community: Community; sort: CommunitySort } = $props();
  const { community_id: id, name, role, visibility } = $derived(community);
  const posts = useCommunityPosts(
    () => id,
    () => sort,
  );
</script>

<PostList
  name={`community-${id}-${sort}`}
  seenIn="other"
  query={posts}
  card={{ inCommunity: true, communityAdmin: role === 'ADMIN' ? visibility : undefined }}
>
  {#snippet empty()}
    <Empty
      title="No posts yet"
      text={role ? 'Write the first one. A question works better than a welcome.' : 'Join, and write the first one.'}
    >
      {#if role}
        <button
          type="button"
          class="button is-solid"
          onclick={() => compose.open({ community: { id: id, name: name } })}
        >
          Post here
        </button>
      {/if}
    </Empty>
  {/snippet}
</PostList>
