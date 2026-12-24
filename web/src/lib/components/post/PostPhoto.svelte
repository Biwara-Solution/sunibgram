<script lang="ts">
  import Avatar from '#lib/components/shared/Avatar.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import { useFollowUser } from '#lib/hooks/useFollowUser.svelte.ts';
  import { openedProfileFrom } from '#lib/openedFrom.ts';
  import type { FeedAuthor } from '#lib/services/threads.ts';

  interface PostPhotoProps {
    author: FeedAuthor;
    size?: number;
    /** The post the photo sits on. */
    post?: number;
    /** Shows a small plus that follows the author. */
    canFollow?: boolean;
  }
  let { author, size = 36, post, canFollow }: PostPhotoProps = $props();
  const { follow } = useFollowUser(
    () => author.id,
    () => post,
  );
</script>

<span class="post-photo">
  <!-- The name beside it is the same link, so the keyboard and the screen reader skip this one. -->
  <a
    href={`/profile/${author.id}`}
    tabindex="-1"
    aria-hidden="true"
    onclick={() => post && openedProfileFrom(author.id, post)}
  >
    <Avatar username={author.username} avatarUrl={author.avatar_url} {size} />
  </a>
  {#if canFollow}
    <button type="button" aria-label={`Follow ${author.username}`} onclick={() => follow.mutate()}>
      <Icon name="Plus" size={12} stroke-width={3} />
    </button>
  {/if}
</span>
