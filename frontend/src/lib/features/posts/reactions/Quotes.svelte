<script lang="ts">
  import EndlessList from '#lib/ui/list/EndlessList.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
  import { getQuotes } from './api.ts';
  import PostCard from '#lib/features/posts/view/PostCard.svelte';
  import PostSkeletons from '#lib/features/posts/view/PostSkeletons.svelte';

  let { postId }: { postId: number } = $props();
  const query = usePages(
    () => ['threads', 'quotes', postId],
    (params, token) => getQuotes(postId, params, token),
    () => ({ freshFor: 0 }),
  );
</script>

<EndlessList {query} id={(post) => post.id}>
  {#snippet row(post)}
    <PostCard {post} />
  {/snippet}{#snippet loading()}
    <PostSkeletons />
  {/snippet}{#snippet empty()}
    <Empty title="No quotes to show" />
  {/snippet}
</EndlessList>
