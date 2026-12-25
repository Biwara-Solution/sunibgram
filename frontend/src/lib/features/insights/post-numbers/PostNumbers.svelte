<script lang="ts">
  import { goto } from '$app/navigation';
  import InsightsFailed from '#lib/features/insights/InsightsFailed.svelte';
  import InsightsLoading from '#lib/features/insights/InsightsLoading.svelte';
  import NumberList from '#lib/features/insights/NumberList.svelte';
  import NumberRow from '#lib/features/insights/NumberRow.svelte';
  import { since } from '#lib/features/insights/parts.ts';
  import PostCard from '#lib/features/posts/view/PostCard.svelte';
  import PostSkeleton from '#lib/features/posts/view/PostSkeleton.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { usePostInsights } from './usePostInsights.svelte.ts';

  let { id }: { id: number } = $props();
  const postInsightsResult = usePostInsights(() => id);
  const { post, numbers, isGone, isForbidden, failed, retry } = $derived(postInsightsResult);
</script>

{#if isGone}
  <Empty title="This post is gone" text="It was deleted, or the link is wrong.">
    <a href="/insights" class="button">See all insights</a>
  </Empty>
{:else if isForbidden}
  <Empty icon="Lock" title="Only the owner can see this">
    <a href={post ? `/profile/${post.author.id}` : '/profile'} class="button">Back to profile</a>
  </Empty>
{:else if failed}
  <InsightsFailed onRetry={retry} />
{:else if !post || !numbers}
  <PostSkeleton />
  <InsightsLoading />
{:else}
  <PostCard {post} first hideParent onDeleted={() => goto('/insights', { replace: true })} />
  <NumberList>
    <NumberRow
      label="Views"
      text={numbers.counted_since ? since(numbers.counted_since) : undefined}
      value={numbers.views}
    />
    <NumberRow label="Replies" value={post.stats.comments} />
    <NumberRow label="Profile visits" text="People who opened your profile from it" value={numbers.profile_visits} />
    <NumberRow label="Follows" text="People who followed you from it" value={numbers.follows} />
  </NumberList>
{/if}
