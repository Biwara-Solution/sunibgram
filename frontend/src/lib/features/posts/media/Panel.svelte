<script lang="ts">
  import { useThreadChain } from '#lib/features/posts/show-post/useThread.svelte.ts';
  import type { ThreadItem } from '#lib/features/posts/post.ts';
  import { postIdOf } from '#lib/features/posts/threadCache.ts';
  import { shortTimeAgo } from '#lib/platform/time/time.ts';
  import PostCard from '#lib/features/posts/view/PostCard.svelte';
  import PostHead from '#lib/features/posts/view/PostHead.svelte';
  import PostPhoto from '#lib/features/posts/view/PostPhoto.svelte';
  import PostText from '#lib/features/posts/view/PostText.svelte';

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
  {#if thread.query.isPending}
    <span class="bone" style:height="96px" style:margin="20px"></span>
  {/if}
  {#if thread.query.isError && !thread.query.data}
    <p class="viewer-note">Couldn't load the replies.</p>
  {/if}
  {#if thread.query.data && all.length === 0}
    <p class="viewer-note">No replies yet</p>
  {/if}
  {#each all as reply (reply.id)}
    <PostCard post={reply} hideParent />
  {/each}
</aside>
