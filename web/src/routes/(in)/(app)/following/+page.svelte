<script lang="ts">
  import ComposerRow from '#lib/components/feed/ComposerRow.svelte';
  import FeedLinks from '#lib/components/feed/FeedLinks.svelte';
  import PostList from '#lib/components/feed/PostList.svelte';
  import Page from '#lib/components/layout/Page.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { useFollowingThreads } from '#lib/hooks/useFollowingThreads.svelte.ts';
  import { useMyProfile } from '#lib/hooks/useMyProfile.svelte.ts';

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
