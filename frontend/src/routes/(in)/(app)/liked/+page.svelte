<script lang="ts">
  import PostList from '#lib/features/posts/list/PostList.svelte';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useMyLikes } from '#lib/features/posts/likes/useMyLikes.svelte.ts';

  const likes = useMyLikes();
</script>

<Page title="Liked" back="/">
  <p class="feed-intro">Only you can see this list.</p>
  <PostList name="liked" query={likes}>
    {#snippet empty()}
      <Empty icon="Heart" title="No likes yet" text="Posts you like collect here, newest first." />
    {/snippet}
  </PostList>
</Page>
