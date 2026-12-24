<script lang="ts">
  import { useThreadChain } from '#lib/hooks/useThread.svelte.ts';
  import type { ThreadItem } from '#lib/services/threads.ts';
  import { postIdOf } from '#lib/threadCache.ts';
  import { shortTimeAgo } from '#lib/utils.ts';
  import PostCard from './PostCard.svelte';
  import PostHead from './PostHead.svelte';
  import PostPhoto from './PostPhoto.svelte';
  import PostText from './PostText.svelte';

  let { post }: { post: ThreadItem } = $props();
  const thread = useThreadChain(() => postIdOf(post));
  const all = $derived([...thread.chain, ...thread.replies]);
</script>

<aside class="viewer-panel" aria-label="Post and replies">
  <div class="post" style:border-bottom="1px solid var(--line)">
    <div class="post-row">
      <PostPhoto author={post.author} post={postIdOf(post)} />
      <div>
        <PostHead
          id={postIdOf(post)}
          author={post.author}
          time={shortTimeAgo(post.time_ago)}
          exactTime={post.created_at}
        />
        <PostText text={post.content} full />
      </div>
    </div>
  </div>
  {#if thread.query.isLoading}
    <span class="bone" style:height="96px" style:margin="20px"></span>
  {/if}
  {#if thread.failed}
    <p class="viewer-note">Couldn't load the replies.</p>
  {/if}
  {#if thread.query.data && all.length === 0}
    <p class="viewer-note">No replies yet</p>
  {/if}
  {#each all as reply (reply.id)}
    <PostCard post={reply} hideParent />
  {/each}
</aside>
