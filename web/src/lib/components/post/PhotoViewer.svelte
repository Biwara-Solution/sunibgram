<script lang="ts">
  import { goto } from '$app/navigation';
  import { MediaQuery } from 'svelte/reactivity';
  import DialogShell from '#lib/components/ui/DialogShell.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import PhotoStage from '#lib/components/ui/PhotoStage.svelte';
  import type { ThreadItem } from '#lib/services/threads.ts';
  import { postIdOf } from '#lib/threadCache.ts';
  import Panel from './Panel.svelte';
  import PostActions from './PostActions.svelte';

  let { post, start, onClose }: { post: ThreadItem; start: number; onClose: () => void } = $props();
  const wide = new MediaQuery('(min-width: 1000px)');
  let panel = $state(true);
  const photos = $derived(
    post.media.map((m, i) => ({
      url: m.url,
      alt: `Photo ${i + 1} of ${post.media.length} by ${post.author.username}`,
      width: m.width,
      height: m.height,
    })),
  );
</script>

<DialogShell label={`Photo by ${post.author.username}`} class="viewer" {onClose}>
  <PhotoStage {photos} {start} {onClose}>
    {#if wide.current}
      <button
        type="button"
        class="icon-button viewer-toggle"
        aria-label={panel ? 'Hide replies' : 'Show replies'}
        onclick={() => (panel = !panel)}
      >
        <Icon name={panel ? 'PanelClose' : 'PanelOpen'} size={22} />
      </button>
    {/if}
    <PostActions
      {post}
      onReply={() => {
        // Closing goes one step back first.
        window.addEventListener('popstate', () => goto(`/thread/${postIdOf(post)}#reply`), { once: true });
        onClose();
      }}
    />
  </PhotoStage>
  {#if wide.current && panel}
    <Panel {post} />
  {/if}
</DialogShell>
