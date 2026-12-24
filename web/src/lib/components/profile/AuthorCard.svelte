<script lang="ts">
  import Avatar from '#lib/components/shared/Avatar.svelte';
  import FacultyTag from '#lib/components/shared/FacultyTag.svelte';
  import FollowButton from '#lib/components/shared/FollowButton.svelte';
  import MessageButton from '#lib/components/shared/MessageButton.svelte';
  import { useProfile } from '#lib/hooks/useProfile.svelte.ts';
  import { useThreadChain } from '#lib/hooks/useThread.svelte.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';
  import { shortCount } from '#lib/utils.ts';

  /** Who wrote the open post. Uses the data that the page has loaded. */
  let { postId }: { postId: number } = $props();
  const authorId = $derived(useThreadChain(() => postId).post?.author.id);
  const profileResult = useProfile(() => authorId);
  const author = $derived(profileResult.data);
  const followers = $derived(author?.followers_count ?? 0);
</script>

{#if author}
  <section class="author-card">
    <div class="author-card-head">
      <div>
        <a href={`/profile/${author.id}`} class="link truncate">
          {author.name || author.username}
        </a>
        <p>
          <span class="truncate">{author.username}</span>
          <FacultyTag name={author.faculty?.faculty_name} />
        </p>
      </div>
      <Avatar username={author.username} avatarUrl={author.avatar} size={52} />
    </div>
    {#if author.bio}
      <p class="author-card-bio">{author.bio}</p>
    {/if}
    <p class="author-card-count">
      {shortCount(followers)}
      {followers === 1 ? 'follower' : 'followers'}
    </p>
    {#if author.id !== auth.user?.id}
      <div class="author-card-buttons">
        {#key author.id}
          <FollowButton
            userId={author.id}
            username={author.username}
            initialFollowing={!!author.is_following}
            isPrivate={author.is_private}
          />
        {/key}
        <MessageButton userId={author.id} />
      </div>
    {/if}
  </section>
{/if}
