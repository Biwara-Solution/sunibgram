<script lang="ts">
  import ComposerRow from '#lib/features/posts/create-post/ComposerRow.svelte';
  import FeedLinks from '#lib/features/feeds/list-feeds/FeedLinks.svelte';
  import HomeMenu from '#lib/features/home/for-you/HomeMenu.svelte';
  import PostList from '#lib/features/posts/list/PostList.svelte';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useFeedFromTop } from '#lib/features/home/for-you/useFeedFromTop.svelte.ts';
  import { useFeedNewCount } from '#lib/features/home/for-you/useFeedNewCount.svelte.ts';
  import { useThreads } from '#lib/features/home/for-you/useThreads.svelte.ts';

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
