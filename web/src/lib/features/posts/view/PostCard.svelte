<script lang="ts">
  import { goto } from '$app/navigation';
  import { untrack } from 'svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { useFoldPost } from '#lib/features/posts/hide/usePostModeration.svelte.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import { postIdOf } from '#lib/features/posts/threadCache.ts';
  import { shortTimeAgo, timeAgo, timeLeft } from '#lib/platform/time/time.ts';
  import PostActions from './PostActions.svelte';
  import PostHead from './PostHead.svelte';
  import PostMedia from '#lib/features/posts/media/PostMedia.svelte';
  import PostMenu from './PostMenu.svelte';
  import PostPhoto from './PostPhoto.svelte';
  import PostPoll from '#lib/features/posts/vote/PostPoll.svelte';
  import PostText from './PostText.svelte';
  import QuotedPost from './QuotedPost.svelte';
  import type { PostCardProps } from './postCard.ts';

  let {
    post,
    main,
    line,
    hideParent,
    inCommunity,
    communityAdmin,
    onProfile,
    inEvent,
    eventOrganiser,
    note,
    first,
    onReply,
    onDeleted,
  }: PostCardProps = $props();
  const fold = useFoldPost(() => post);
  let editing = $state(false);
  let foldedHere = $state(false);
  let photo = $state<number>();
  let card = $state<HTMLElement>();
  const away = $derived(editing || (foldedHere && !!post.folded));
  let wasAway = false;
  // The button that brought the post back is gone, so the keyboard goes on at the menu of the post.
  $effect(() => {
    if (wasAway && !away && document.activeElement === document.body) {
      card?.querySelector<HTMLElement>('[aria-label="More options for this post"]')?.focus({ preventScroll: true });
    }
    wasAway = away;
  });
  const id = $derived(postIdOf(post));
  const author = $derived(post.author);
  const parent = $derived(hideParent ? undefined : post.parent_context);
  const canFollow = $derived(author.id !== auth.user?.id && post.is_following === false);
  const foldedText = $derived(
    post.folded &&
      {
        hide: 'Hidden. You will see fewer posts like this one in For you.',
        mute: `Muted ${author.username}. You no longer see their posts.`,
        block: `Blocked ${author.username}. You no longer see each other.`,
      }[post.folded],
  );
  // The menu that had the focus is gone.
  const focusHere = (button: HTMLElement) => {
    if (untrack(() => foldedHere)) button.focus();
  };
  const openPost = (e: MouseEvent) => {
    const inControl = (e.target as HTMLElement).closest(
      'a, button, video, input, textarea, label, dialog, [role=menu], .post-quote',
    );
    if (main || editing || inControl || window.getSelection()?.toString()) return;
    void goto(`/thread/${id}`);
  };
</script>

{#snippet body()}
  {#if editing}
    {#await import('#lib/features/posts/edit-post/EditPost.svelte') then { default: EditPost }}
      <EditPost {post} onClose={() => (editing = false)} />
    {/await}
  {:else}
    <PostText text={post.content} full={main} />
    {#if post.poll}
      <PostPoll {post} poll={post.poll} />
    {:else}
      <PostMedia media={post.media} author={author.username} {first} onOpen={(value) => (photo = value)} />
    {/if}
    {#if post.quote}
      <QuotedPost {...post.quote} />
    {/if}
    {#if !inEvent && post.event_id && post.event_name}
      <a href={`/events/${post.event_id}`} class="post-event">
        <Icon name="Calendar" size={20} />
        <span class="truncate">{post.event_name}</span>
      </a>
    {/if}
    {#if post.ends_at}
      <p class="day-note">
        {author.id === auth.user?.id
          ? 'Only you see who liked it and the numbers.'
          : `Replies go to ${author.username} as a message.`}
      </p>
    {/if}
    <PostActions {post} {onReply} />
  {/if}
{/snippet}

{#if post.folded}
  <div class="post-folded">
    <p>{foldedText}</p>
    <button
      type="button"
      class="button is-small"
      {@attach focusHere}
      onclick={() => fold.mutate({ kind: post.folded!, undo: true })}
    >
      Undo
    </button>
  </div>
{:else}
  <!-- The time in the head is the real link. A click on empty space is a shortcut for it. -->
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
  <article bind:this={card} class={['post', main && 'is-main']} data-line={line || undefined} onclick={openPost}>
    {#if post.reposted_by_username}
      <p class="post-note">
        <Icon name="Repeat2" size={15} />
        <a href={`/profile/${post.reposted_by_id}`} class="link">
          Reposted by {post.reposted_by_id === auth.user?.id ? 'you' : post.reposted_by_username}
        </a>
      </p>
    {/if}
    {#if note}
      <p class="post-note">{note}</p>
    {/if}
    {#if (onProfile && post.is_pin) || (inCommunity && post.pinned_by_admin) || (inEvent && post.pinned_by_event_admin)}
      <p class="post-note">
        <Icon name="Pin" size={15} /> Pinned
      </p>
    {/if}
    {#if post.ends_at}
      <p class="post-note">
        <Icon name="Clock" size={15} />
        {timeLeft(post.ends_at)}
      </p>
    {/if}
    {#if parent}
      <div class="post-row" data-line>
        <PostPhoto author={parent.author} post={parent.id} />
        <div class="post-parent">
          <PostHead
            id={parent.id}
            author={parent.author}
            time={shortTimeAgo(timeAgo(parent.created_at))}
            exactTime={parent.created_at}
          />
          <PostText text={parent.content} />
          <PostMedia media={parent.media} author={parent.author.username} />
          {#if parent.quote}
            <QuotedPost {...parent.quote} />
          {/if}
        </div>
      </div>
    {/if}
    <div class="post-row" data-line={line || undefined}>
      <PostPhoto {author} post={id} {canFollow} />
      <div>
        <PostHead
          {id}
          {author}
          community={inCommunity ? undefined : post.community}
          time={shortTimeAgo(post.time_ago)}
          exactTime={post.created_at}
        >
          <PostMenu
            {post}
            {communityAdmin}
            {eventOrganiser}
            onEdit={() => (editing = true)}
            onFold={(kind) => {
              foldedHere = true;
              fold.mutate({ kind });
            }}
            {onDeleted}
          />
        </PostHead>
        {#if !main}
          {@render body()}
        {/if}
      </div>
    </div>
    {#if main}
      {@render body()}
    {/if}
    {#if photo !== undefined}
      {#await import('#lib/features/posts/media/PhotoViewer.svelte') then { default: PhotoViewer }}
        <PhotoViewer {post} start={photo} onClose={() => (photo = undefined)} />
      {/await}
    {/if}
  </article>
{/if}
