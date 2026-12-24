<script lang="ts">
  import ComposerRow from '#lib/features/posts/create-post/ComposerRow.svelte';
  import FeedLinks from '#lib/features/feeds/list-feeds/FeedLinks.svelte';
  import PostList from '#lib/features/posts/list/PostList.svelte';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useFollowingThreads } from '#lib/features/home/following/useFollowingThreads.svelte.ts';
  import { useMyProfile } from '#lib/features/people/my-profile/useMyProfile.svelte.ts';

  const feed = useFollowingThreads();
  const me = useMyProfile();
  // Without the profile nothing says that they follow nobody.
  const followsNobody = $derived(me.data?.following_count === 0);
</script>

<Page title="Following">
  <FeedLinks />
  <ComposerRow />
  <PostList seenIn="following" name="following" query={feed}>
    {#snippet end()}You are up to date.{/snippet}
    {#snippet empty()}
      <Empty
        icon="User"
        title={followsNobody ? 'You do not follow anyone yet' : 'No posts yet'}
        text="Posts from people you follow show here, newest first."
      >
        <a href="/explore" class="button is-solid">Find people</a>
      </Empty>
    {/snippet}
  </PostList>
</Page>
