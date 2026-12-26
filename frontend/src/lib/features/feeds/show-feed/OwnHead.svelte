<script lang="ts">
  import { copyLink } from '#lib/ui/link/copyLink.ts';
  import { whatIsInFeed } from '#lib/features/feeds/feedText.ts';
  import type { OpenFeed } from '#lib/features/feeds/feed.ts';
  import type { Opened } from './parts.ts';

  let { feed, onOpen }: { feed: OpenFeed; onOpen: (what: Opened) => void } = $props();
</script>

<div class="feed-intro">
  <p>
    {whatIsInFeed(feed)} Newest first. {feed.is_public
      ? 'Anyone with the link can follow this feed.'
      : 'Only you see this feed.'}
  </p>
  <div class="feed-intro-buttons">
    <button type="button" class="button is-small" onclick={() => onOpen('edit')}>Edit feed</button>
    <button
      type="button"
      class="button is-small"
      onclick={() => (feed.is_public ? copyLink(`/feeds/${feed.id}`) : onOpen('share'))}
    >
      Share
    </button>
  </div>
</div>
