<script lang="ts">
  import Problem from '#lib/ui/state/Problem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { whatIsInFeed } from '#lib/features/feeds/feedText.ts';
  import { useAddFeed } from '#lib/features/feeds/save-feed/useSaveFeed.svelte.ts';
  import type { OpenFeed } from '#lib/features/feeds/feed.ts';

  let { feed }: { feed: OpenFeed } = $props();
  const add = useAddFeed(() => feed.id);
</script>

<div class="feed-intro">
  <p>
    By <a href={`/profile/${feed.owner_id}`} class="link">{feed.owner_name}</a>. {whatIsInFeed(feed)} Newest first.
  </p>
  <!-- Not disabled while it saves: the button would lose the focus. -->
  <button
    type="button"
    class={['button', !feed.added && 'is-solid']}
    onclick={() => !add.isPending && add.mutate(!feed.added)}
  >
    {feed.added ? 'Remove from your feeds' : 'Add to your feeds'}
  </button>
  {#if add.isError}
    <Problem>
      {errorText(add.error, "Couldn't change your feeds. Try again.")}
    </Problem>
  {/if}
</div>
