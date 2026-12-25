<script lang="ts" module>
  /** Where the reader was in each list: the first post on the screen, and how far it had moved up. */
  const places = new Map<string, { post: string; top: number }>();
</script>

<script lang="ts">
  import { onNavigate } from '$app/navigation';
  import { untrack, type Snippet } from 'svelte';
  import type { Attachment } from 'svelte/attachments';
  import { cameBack } from '#lib/platform/lists/cameBack.ts';
  import PostCard from '#lib/features/posts/view/PostCard.svelte';
  import PostSkeleton from '#lib/features/posts/view/PostSkeleton.svelte';
  import PostSkeletons from '#lib/features/posts/view/PostSkeletons.svelte';
  import type { PostCardProps } from '#lib/features/posts/view/postCard.ts';
  import Empty from '#lib/ui/state/Empty.svelte';
  import type { Pages } from '#lib/platform/lists/usePages.svelte.ts';
  import type { ViewPlace } from '#lib/features/insights/insights.ts';
  import type { ThreadItem, ThreadListResponse } from '#lib/features/posts/post.ts';
  import PostSlot from './PostSlot.svelte';

  interface PostListProps {
    query: Pages<ThreadListResponse>;
    /** The posts to show, when the list has more in it than its page wants. */
    posts?: ThreadItem[];
    /** Names the list, so Back returns to the same place in it. */
    name: string;
    empty: Snippet;
    /** Shown when the first page did not load. */
    failed?: Snippet;
    /** Shown under the last post. */
    end?: Snippet;
    /** Counts the posts that were on the screen as seen here. */
    seenIn?: ViewPlace;
    card?: Omit<PostCardProps, 'post' | 'first' | 'note'>;
    /** Why a post is in this list, above it. */
    note?: (post: ThreadItem) => string | undefined;
  }
  let { query, posts: chosen, name, empty, failed, end, seenIn, card, note }: PostListProps = $props();
  const data = $derived(query.data);

  // The server can rank a feed again in the middle of a visit, and then a post can come back.
  const posts = $derived.by(() => {
    if (chosen) return chosen;
    const byId = new Map<number, ThreadItem>();
    data?.pages.forEach((page) => page.data.forEach((post) => byId.has(post.id) || byId.set(post.id, post)));
    return [...byId.values()];
  });

  // Four screens before the end the next page starts to load. It asks again when a short page did not fill them.
  const pages = $derived(data?.pages.length ?? 0);
  const canLoad = $derived(query.hasNextPage && !query.isFetchNextPageError);
  const loadEarly: Attachment = (edge) => {
    void pages;
    if (!canLoad) return;
    const observer = new IntersectionObserver(
      ([entry]) => entry.isIntersecting && void query.fetchNextPage({ cancelRefetch: false }),
      { root: edge.closest('.board-scroll'), rootMargin: '0px 0px 400% 0px' },
    );
    observer.observe(edge);
    return () => observer.disconnect();
  };

  let shown: { ul: Element; name: string } | undefined;
  onNavigate(() => {
    if (!shown) return;
    for (const slot of shown.ul.children) {
      const { top, bottom } = slot.getBoundingClientRect();
      if (bottom <= 0) continue;
      places.set(shown.name, { post: (slot as HTMLElement).dataset.postId!, top });
      return;
    }
  });

  const keepPlace: Attachment = (ul) => {
    shown = { ul, name };
    const place = places.get(name);
    let frame = 0;
    if (place && untrack(cameBack)) {
      const scroller = ul.closest('.board-scroll') ?? window;
      // Posts get their real height when they come near the screen, so it takes a few frames to settle.
      const settle = (left: number) => {
        const slot = ul.querySelector(`[data-post-id="${place.post}"]`);
        if (!slot) return;
        scroller.scrollBy(0, slot.getBoundingClientRect().top - place.top);
        if (left > 0) frame = requestAnimationFrame(() => settle(left - 1));
      };
      settle(4);
    }
    return () => {
      cancelAnimationFrame(frame);
      shown = undefined;
    };
  };
</script>

{#if !data}
  {#if !query.isError}
    <PostSkeletons />
  {:else if failed}
    {@render failed()}
  {:else}
    <Empty icon="AlertTriangle" title="Couldn't load posts">
      <button type="button" class="button is-solid" onclick={() => void query.refetch()}>Try again</button>
    </Empty>
  {/if}
{:else if posts.length === 0 && !query.hasNextPage}
  {@render empty()}
{:else}
  <ul {@attach keepPlace} class="post-list">
    {#each posts as post, i (post.id)}
      <PostSlot id={post.id} {seenIn}>
        <PostCard {post} first={i < 2} note={note?.(post)} {...card} />
      </PostSlot>
    {/each}
  </ul>
  <div {@attach loadEarly}></div>
  {#if query.isFetchingNextPage}
    <PostSkeleton />
  {:else if query.isFetchNextPageError}
    <p role="alert" class="list-note">
      Couldn't load more. <button type="button" class="link" onclick={() => void query.fetchNextPage()}>Try again</button>
    </p>
  {/if}
  {#if !query.hasNextPage && end}
    <div class="list-note">{@render end()}</div>
  {/if}
{/if}
