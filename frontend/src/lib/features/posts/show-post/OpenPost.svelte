<script lang="ts" module>
  import { goto } from '$app/navigation';
  import { cameBack } from '#lib/platform/lists/cameBack.ts';
  import ReplyBox from '#lib/features/posts/create-post/ReplyBox.svelte';
  import PostList from '#lib/features/posts/list/PostList.svelte';
  import PostCard from '#lib/features/posts/view/PostCard.svelte';
  import PostHidden from '#lib/features/posts/view/PostHidden.svelte';
  import PostSkeleton from '#lib/features/posts/view/PostSkeleton.svelte';
  import PostSkeletons from '#lib/features/posts/view/PostSkeletons.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import { useCommunity } from '#lib/features/communities/show-community/useCommunity.svelte.ts';
  import { useThreadChain } from './useThread.svelte.ts';
  import { watchPost } from '#lib/features/posts/mark-seen/seenPosts.ts';
  import type { ReplySort } from './api.ts';
  import type { ThreadItem } from '#lib/features/posts/post.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';

  const SORTS: { value: ReplySort; label: string }[] = [
    { value: 'top', label: 'Top' },
    { value: 'recent', label: 'Recent' },
  ];

  function whoCanReply({ reply_permission }: ThreadItem, host: string): string {
    return reply_permission === 'MUTUAL'
      ? `Only people ${host} follows, and who follow back, can reply.`
      : `Only people ${host} follows can reply.`;
  }
</script>

<script lang="ts">
  let { id }: { id: number } = $props();
  let sort = $state<ReplySort>('top');
  let showActivity = $state(false);
  const thread = useThreadChain(
    () => id,
    () => sort,
  );
  const { post, ancestors, chain, replies, query, originalId, hidden, isGone, failed, retry } =
    $derived(thread);
  const communityQuery = useCommunity(() => post?.community?.id);
  const community = $derived(communityQuery.data);
  const communityAdmin = $derived(community?.role === 'ADMIN' ? community.visibility : undefined);
  let main = $state<HTMLDivElement>();
  let field = $state<ReplyBox>();
  $effect(() => {
    if (originalId && originalId !== id) void goto(`/thread/${originalId}`, { replace: true });
  });
  // What this post answers appears above it without moving the post on the screen.
  const above = $derived(ancestors.length);
  $effect(() => {
    if (above === 0 || cameBack()) return;
    const toPost = () => main?.scrollIntoView({ block: 'start' });
    toPost();
    // The router moves a new page to its top after this.
    const frame = requestAnimationFrame(toPost);
    return () => cancelAnimationFrame(frame);
  });
  const isOpen = $derived(!!post);
  $effect(() => {
    if (isOpen && window.location.hash === '#reply') field?.focus();
  });
  $effect(() => (isOpen && main ? watchPost(main, 'other') : undefined));
  // Replies to a 24-hour post are messages.
  const isDay = $derived(!!post?.ends_at);
  const writeReply = () => field?.focus();
  // The author of the first post in the conversation decides who can reply.
  const host = $derived((ancestors[0] ?? post)?.author.username ?? '');
</script>

{#if isGone}
  <Empty title="This post is gone" text="It was deleted or hidden by its author, or the link is wrong.">
    <a href="/" class="button is-solid">Back to Home</a>
  </Empty>
{:else if hidden}
  <PostHidden {hidden} />
{:else if failed}
  <Empty title="Couldn't load the post" icon="AlertTriangle">
    <button type="button" class="button is-solid" onclick={retry}>Try again</button>
  </Empty>
{:else if !post}
  <PostSkeleton photo />
  <PostSkeletons />
{:else}
  <div class="open-post">
    {#each ancestors as item (item.id)}
      <PostCard post={item} line hideParent {communityAdmin} />
    {/each}
    <div bind:this={main} data-post-id={id} class="open-post-rest">
      <PostCard
        {post}
        main
        first
        hideParent
        {communityAdmin}
        onReply={writeReply}
        onDeleted={() => goto('/', { replace: true })}
      />
      {#if !isDay && post.cannot_reply}
        <p class="cannot-reply">
          <Icon name="Lock" size={18} />
          {whoCanReply(post, host)}
        </p>
      {:else if !isDay}
        <ReplyBox bind:this={field} {post} />
      {/if}
      {#if !isDay || post.author.id === auth.user?.id}
        <div class="reply-sort">
          {#if !isDay}
            <Menu label="Order of replies" align="start" width={180}>
              {#snippet trigger(props)}
                <button {...props} class="button is-plain">
                  {SORTS.find((s) => s.value === sort)?.label}
                  <Icon name="ChevronDown" size={17} />
                </button>
              {/snippet}
              {#each SORTS as { value, label } (value)}
                <MenuItem
                  icon={sort === value ? 'Check' : undefined}
                  checked={sort === value}
                  onSelect={() => (sort = value)}
                >
                  {label}
                </MenuItem>
              {/each}
            </Menu>
          {/if}
          <button type="button" class="button is-plain" style:margin-left="auto" onclick={() => (showActivity = true)}>
            View activity<Icon name="ChevronRight" size={16} />
          </button>
        </div>
      {/if}
      {#if showActivity}
        {#await import('#lib/features/posts/reactions/PostActivity.svelte') then { default: PostActivity }}
          <PostActivity {post} onClose={() => (showActivity = false)} />
        {/await}
      {/if}
      {#if chain.length > 0}
        <div class="post-chain">
          {#each chain as item, i (item.id)}
            <PostCard post={item} hideParent {communityAdmin} line={i < chain.length - 1} />
          {/each}
        </div>
      {/if}
      <PostList
        {query}
        posts={replies}
        name={`thread-${id}-${sort}`}
        seenIn="other"
        card={{ hideParent: true, communityAdmin }}
      >
        {#snippet empty()}
          {#if chain.length === 0 && !post.cannot_reply && !isDay}
            <Empty title="No replies yet" text={`Be the first to answer ${post.author.username}.`}>
              <button type="button" class="button is-solid" onclick={writeReply}>Write a reply</button>
            </Empty>
          {/if}
        {/snippet}
      </PostList>
    </div>
  </div>
{/if}
