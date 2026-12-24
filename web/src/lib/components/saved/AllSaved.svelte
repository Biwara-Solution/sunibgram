<script lang="ts">
  import PostList from '#lib/components/feed/PostList.svelte';
  import Page from '#lib/components/layout/Page.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { useSavedPosts } from '#lib/hooks/useCollections.svelte.ts';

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
