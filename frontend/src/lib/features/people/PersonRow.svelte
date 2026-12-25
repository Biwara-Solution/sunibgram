<script lang="ts">
  import type { Snippet } from 'svelte';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import FacultyTag from '#lib/features/people/faculty/FacultyTag.svelte';
  import FollowButton from '#lib/features/people/follow/FollowButton.svelte';

  interface PersonRowProps {
    userId: number;
    username: string;
    avatarUrl?: string | null;
    faculty?: string | null;
    isFollowing: boolean;
    /** The second line: a name, or why this person is in the list. */
    text: string;
    /** Sits at the end of the row, in place of the Follow button. */
    action?: Snippet;
    /** Where profiles cannot be opened yet. */
    noLink?: boolean;
  }
  let { userId, username, avatarUrl, faculty, isFollowing, text, action, noLink }: PersonRowProps = $props();
  const isMe = $derived(auth.user?.id === userId);
</script>

<div class="person-row">
  <Avatar {username} {avatarUrl} size={36} />
  <div>
    <p>
      {#if noLink}
        <b class="truncate">{username}</b>
      {:else}
        <a href={`/profile/${userId}`} class="link truncate">
          {username}
        </a>
      {/if}
      <FacultyTag name={faculty} />
    </p>
    <p class="truncate">{text}</p>
  </div>
  {#if action}
    {@render action()}
  {:else if !isMe}
    <FollowButton {userId} {username} initialFollowing={isFollowing} />
  {/if}
</div>
