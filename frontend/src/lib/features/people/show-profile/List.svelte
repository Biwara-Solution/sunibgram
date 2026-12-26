<script lang="ts">
  import PostList from '#lib/features/posts/list/PostList.svelte';
  import { useProfilePosts, type ProfileList } from './useProfilePosts.svelte.ts';
  import type { UserProfile } from '#lib/features/people/profile.ts';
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
