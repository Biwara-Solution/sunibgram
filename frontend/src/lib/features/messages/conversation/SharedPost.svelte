<script lang="ts">
  import { decodeMentionsForEditing } from '#lib/features/people/mention/mentions.ts';
  import type { SharedThreadEmbed } from '#lib/features/messages/room.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';

  let { post }: { post: SharedThreadEmbed } = $props();
  const authorId = $derived(post.author?.user_id);
  const username = $derived(post.author?.username);
</script>

{#if post.deleted || !post.author}
  <p class="is-gone">This post is not available.</p>
{:else}
  <a href={`/thread/${post.thread_id}`} class="shared-post">
    <b class="truncate">
      {!post.is_day_post ? username : authorId === auth.user?.id ? 'Your 24-hour post' : `${username}, 24-hour post`}
    </b>
    <span>{decodeMentionsForEditing(post.content).text || 'Photo or video'}</span>
    {#if post.community_name}
      <small class="truncate">in {post.community_name}</small>
    {/if}
  </a>
{/if}
