<script lang="ts">
  import PostList from '#lib/components/feed/PostList.svelte';
  import { useProfilePosts, type ProfileList } from '#lib/hooks/useProfilePosts.svelte.ts';
  import type { UserProfile } from '#lib/services/profile.ts';
  import Nothing from './Nothing.svelte';

  let { list, user, isOwn }: { list: ProfileList; user: UserProfile; isOwn?: boolean } = $props();
  const posts = useProfilePosts(
    () => user.id,
    () => list,
  );
</script>

<PostList
  name={`profile-${user.id}-${list}`}
  seenIn="profile"
  query={posts}
  card={{ onProfile: list === 'threads' }}
>
  {#snippet empty()}
    <Nothing {list} {user} {isOwn} />
  {/snippet}
</PostList>
