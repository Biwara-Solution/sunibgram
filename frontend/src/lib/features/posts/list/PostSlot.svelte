<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Attachment } from 'svelte/attachments';
  import { watchFar } from '#lib/ui/list/farPosts.ts';
  import { watchPost } from '#lib/features/posts/mark-seen/seenPosts.ts';
  import type { ViewPlace } from '#lib/features/insights/insights.ts';

  let { id, seenIn, children }: { id: number; seenIn?: ViewPlace; children: Snippet } = $props();
  /** Set while the post is far away: the height it had. */
  let away = $state<number>();
  const seen: Attachment<HTMLElement> = (slot) => (seenIn ? watchPost(slot, seenIn) : undefined);
  const far: Attachment<HTMLElement> = (slot) => watchFar(slot, (height) => (away = height));
</script>

<li
  {@attach seen}
  {@attach far}
  class="post-slot"
  data-post-id={id}
  style:height={away === undefined ? undefined : `${away}px`}
  style:content-visibility={away === undefined ? undefined : 'visible'}
  onclickcapture={(e) => {
    // Opened text must not close again behind the reader's back.
    if ((e.target as HTMLElement).closest('.post-more')) e.currentTarget.dataset.keep = 'true';
  }}
>
  {#if away === undefined}
    {@render children()}
  {/if}
</li>
