<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { toast } from 'svelte-sonner';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import { useThreadActions } from '#lib/features/posts/react/useThreadActions.svelte.ts';
  import type { ThreadItem } from '#lib/features/posts/post.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import { compose } from '#lib/features/posts/create-post/compose.svelte.ts';
  import { postIdOf } from '#lib/features/posts/threadCache.ts';
  import Count from './Count.svelte';

  interface PostActionsProps {
    post: ThreadItem;
    /** Without it, Reply opens the window for a reply. */
    onReply?: () => void;
  }
  let { post, onReply }: PostActionsProps = $props();
  const act = useThreadActions(() => post);
  const mine = $derived(auth.user?.id === post.author.id);
  let opened = $state<'share' | 'collections' | 'message'>();
  let held: ReturnType<typeof setTimeout> | undefined;
  let heldLong = false;
  const id = $derived(postIdOf(post));
  const { stats } = $derived(post);
  const close = () => (opened = undefined);
  // Nobody but its author sees the numbers of a 24-hour post, and replies are private.
  const isDay = $derived(!!post.ends_at);
  // The page of the post says who can reply.
  const reply = () => {
    if (post.cannot_reply && page.url.pathname === `/thread/${id}`) toast('You cannot reply to this post');
    else if (onReply) onReply();
    else if (post.cannot_reply) void goto(`/thread/${id}`);
    else compose.open({ replyTo: post });
  };
  const save = () => {
    // A long press already opened the collections.
    if (heldLong) {
      heldLong = false;
      return;
    }
    act('save');
    if (post.is_bookmarked) toast('Removed from Saved');
    else toast('Saved', { action: { label: 'Add to a collection', onClick: () => (opened = 'collections') } });
  };
</script>

{#if isDay && !mine}
  <div class="post-actions">
    <button
      type="button"
      aria-label="Like"
      aria-pressed={!!post.is_liked}
      class={post.is_liked ? 'is-liked' : undefined}
      onclick={() => act('like')}
    >
      <Icon name="Heart" fill={post.is_liked ? 'currentColor' : 'none'} />
    </button>
    <button type="button" aria-label="Reply in a message" onclick={() => (opened = 'message')}>
      <Icon name="MessageCircle" />
    </button>
    {#if opened === 'message'}
      {#await import('#lib/features/posts/share/MessageReply.svelte') then { default: MessageReply }}
        <MessageReply {post} onClose={close} />
      {/await}
    {/if}
  </div>
{:else}
  <div class="post-actions">
    <button
      type="button"
      aria-label={`Like, ${stats.likes}`}
      aria-pressed={!!post.is_liked}
      class={post.is_liked ? 'is-liked' : undefined}
      onclick={() => act('like')}
    >
      <Icon name="Heart" fill={post.is_liked ? 'currentColor' : 'none'} />
      <Count n={stats.likes} />
    </button>
    <button
      type="button"
      aria-label={isDay ? `Replies in your messages, ${stats.comments}` : `Reply, ${stats.comments}`}
      onclick={isDay ? () => goto('/messages') : reply}
    >
      <Icon name="MessageCircle" />
      <Count n={stats.comments} />
    </button>
    <Menu label="Repost or quote" width={200} align="start">
      {#snippet trigger(props)}
        <button
          {...props}
          aria-label={`Repost or quote, ${stats.reposts}`}
          class={post.is_reposted ? 'is-on' : undefined}
        >
          <Icon name="Repeat2" {...post.is_reposted && { strokeWidth: 2.6 }} />
          <Count n={stats.reposts} />
        </button>
      {/snippet}
      <MenuItem icon="Repeat2" onSelect={() => act('repost')}>
        {post.is_reposted ? 'Remove repost' : 'Repost'}
      </MenuItem>
      <MenuItem icon="Quote" onSelect={() => compose.open({ quote: post })}>Quote</MenuItem>
    </Menu>
    <button type="button" aria-label={`Share, ${stats.shares}`} onclick={() => (opened = 'share')}>
      <Icon name="Share2" />
      <Count n={stats.shares} />
    </button>
    <button
      type="button"
      aria-label="Save"
      aria-pressed={!!post.is_bookmarked}
      class={post.is_bookmarked ? 'is-on' : undefined}
      title="Hold to choose a collection"
      onclick={save}
      oncontextmenu={(e) => {
        e.preventDefault();
        clearTimeout(held);
        opened = 'collections';
      }}
      onpointerdown={(e) => {
        heldLong = false;
        if (e.button !== 0) return;
        held = setTimeout(() => {
          heldLong = true;
          opened = 'collections';
        }, 500);
      }}
      onpointerup={() => clearTimeout(held)}
      onpointerleave={() => clearTimeout(held)}
      onpointercancel={() => clearTimeout(held)}
    >
      <Icon name="Bookmark" fill={post.is_bookmarked ? 'currentColor' : 'none'} />
    </button>
    {#if opened === 'share'}
      {#await import('#lib/features/posts/share/ShareModal.svelte') then { default: ShareModal }}
        <ShareModal postId={id} onClose={close} />
      {/await}
    {/if}
    {#if opened === 'collections'}
      {#await import('#lib/features/collections/add-post/SaveToCollection.svelte') then { default: SaveToCollection }}
        <SaveToCollection postId={id} onClose={close} />
      {/await}
    {/if}
  </div>
{/if}
