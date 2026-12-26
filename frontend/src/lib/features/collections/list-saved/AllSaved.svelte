<script lang="ts">
  import PostList from '#lib/features/posts/list/PostList.svelte';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useSavedPosts } from './useCollections.svelte.ts';

  const saved = useSavedPosts();
</script>

<Page title="All saved posts" back="/bookmarks">
  <PostList name="saved" query={saved}>
    {#snippet empty()}
      <Empty icon="Bookmark" title="Nothing saved yet" text="Tap the bookmark under a post to keep it here.">
        <a href="/" class="button">Go to Home</a>
      </Empty>
    {/snippet}
  </PostList>
</Page>
