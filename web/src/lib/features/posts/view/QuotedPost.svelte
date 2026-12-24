<script lang="ts">
  import { goto } from '$app/navigation';
  import type { FeedParentContext, FeedQuote } from '#lib/features/posts/post.ts';
  import { shortTimeAgo, timeAgo } from '#lib/platform/time/time.ts';
  import PostHead from './PostHead.svelte';
  import PostMedia from '#lib/features/posts/media/PostMedia.svelte';
  import PostPhoto from './PostPhoto.svelte';
  import PostText from './PostText.svelte';

  type Shown = Pick<FeedParentContext, 'author' | 'content' | 'media' | 'poll' | 'created_at'>;
  interface QuotedPostProps extends Pick<FeedQuote, 'id' | 'deleted'> {
    post?: Shown;
    /** While writing, a click must not leave the window. */
    still?: boolean;
  }
  /** The post that a quote shows under its own words. */
  let { id, deleted, post, still }: QuotedPostProps = $props();
  const go = $derived(still ? undefined : () => goto(`/thread/${id}`));
  // The time is the real link. A click on empty space is a shortcut for it, as in the post around it.
  const open = (e: MouseEvent) => {
    if ((e.target as HTMLElement).closest('a, button, video') || window.getSelection()?.toString()) return;
    go?.();
  };
</script>

{#if !post}
  <p class="post-quote">{deleted ? 'This post was deleted by its author.' : 'This post is not available.'}</p>
{:else}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="post-quote" data-still={still || undefined} onclick={open}>
    <div class="post-quote-head">
      <PostPhoto author={post.author} post={id} size={22} />
      <PostHead {id} author={post.author} time={shortTimeAgo(timeAgo(post.created_at))} exactTime={post.created_at} />
    </div>
    <PostText text={post.content} />
    {#if post.poll}
      <p style:color="var(--sec)">Poll</p>
    {:else}
      <PostMedia media={post.media} author={post.author.username} onOpen={go} />
    {/if}
  </div>
{/if}
