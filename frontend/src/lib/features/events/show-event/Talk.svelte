<script lang="ts">
  import PostList from '#lib/features/posts/list/PostList.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useEventPosts } from './useEvent.svelte.ts';
  import type { EventDetail } from '#lib/features/events/event.ts';
  import { compose } from '#lib/features/posts/create-post/compose.svelte.ts';

  let { event, isMine }: { event: EventDetail; isMine: boolean } = $props();
  const { id, title, is_joined: isJoined } = $derived(event);
  const canPost = $derived(isMine || isJoined);
  const query = useEventPosts(() => id);
  const hasPosts = $derived(!!query.data?.pages[0].data.length);
</script>

{#snippet write(className: string)}
  <button type="button" class={className} onclick={() => compose.open({ event: { id, name: title } })}>
    Write a post
  </button>
{/snippet}

<section>
  <header class="search-title">
    <h2>Talk about it</h2>
    {#if canPost && hasPosts}
      {@render write('button is-small')}
    {/if}
  </header>
  <PostList name={`event-${id}`} seenIn="other" {query} card={{ inEvent: true, eventOrganiser: isMine }}>
    {#snippet empty()}
      <Empty title="No posts yet" text={canPost ? 'Ask or tell something about this event.' : 'People who join can write about it.'}>
        {#if canPost}
          {@render write('button is-solid')}
        {/if}
      </Empty>
    {/snippet}
  </PostList>
</section>
