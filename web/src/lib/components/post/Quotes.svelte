<script lang="ts">
  import EndlessList from '#lib/components/shared/EndlessList.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { usePostList } from '#lib/hooks/usePostList.svelte.ts';
  import { getQuotes } from '#lib/services/threads.ts';
  import PostCard from './PostCard.svelte';
  import PostSkeletons from './PostSkeletons.svelte';

  let { postId }: { postId: number } = $props();
  const query = usePostList(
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
