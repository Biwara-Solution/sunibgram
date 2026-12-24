<script lang="ts">
  import ComposerRow from '#lib/components/feed/ComposerRow.svelte';
  import FeedLinks from '#lib/components/feed/FeedLinks.svelte';
  import HomeMenu from '#lib/components/feed/HomeMenu.svelte';
  import PostList from '#lib/components/feed/PostList.svelte';
  import Page from '#lib/components/layout/Page.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { useFeedFromTop } from '#lib/hooks/useFeedFromTop.svelte.ts';
  import { useFeedNewCount } from '#lib/hooks/useFeedNewCount.svelte.ts';
  import { useThreads } from '#lib/hooks/useThreads.svelte.ts';

  const feed = useThreads();
  const newPosts = useFeedNewCount(
    () => feed.data?.pages[0]?.meta.last_id ?? 0,
    () => true,
  );
  const showNew = useFeedFromTop();
</script>

<Page title="For you">
  {#snippet extra()}
    <HomeMenu />
  {/snippet}
  <FeedLinks />
  <ComposerRow />
  {#if newPosts.current > 0}
    <div class="new-posts">
      <button type="button" class="button" onclick={showNew}>
        Show {newPosts.current >= 100 ? '100 or more' : newPosts.current} new
        {newPosts.current === 1 ? 'post' : 'posts'}
      </button>
    </div>
  {/if}
  <PostList seenIn="for_you" name="for-you" query={feed}>
    {#snippet end()}That is everything for now.{/snippet}
    {#snippet empty()}
      <Empty
        icon="Users"
        title="Your feed starts with people"
        text="Follow a few students or join a community. Until then you see posts from your faculty."
      >
        <a href="/explore" class="button is-solid">Find people</a>
        <a href="/communities" class="button">Browse communities</a>
      </Empty>
    {/snippet}
  </PostList>
</Page>
