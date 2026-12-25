<script lang="ts" module>
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import type { IconName } from '#lib/ui/icon/icons.ts';
  import type { ThreadItem } from '#lib/features/posts/post.ts';
  import People from './People.svelte';
  import QuotedPost from '#lib/features/posts/view/QuotedPost.svelte';
  import Quotes from './Quotes.svelte';
  import { useReactions } from './postActivity.svelte.ts';

  const PARTS: [Exclude<Part, ''>, string, IconName][] = [
    ['likes', 'Likes', 'Heart'],
    ['reposts', 'Reposts', 'Repeat2'],
    ['quotes', 'Quotes', 'Quote'],
  ];
</script>

<script lang="ts">
  type Part = '' | 'likes' | 'reposts' | 'quotes';
  /** Who liked, reposted and quoted a post. */
  let { post, onClose }: { post: ThreadItem; onClose: () => void } = $props();
  let part = $state<Part>('');
  const all = useReactions(
    () => post.id,
    () => '',
  );
  // The number of quotes comes with the list of people. Until then there is no row for it, not a 0.
  const counts = $derived({
    likes: post.stats.likes,
    reposts: post.stats.reposts,
    quotes: all.data?.pages[0]?.meta.quotes,
  });
</script>

{#if part}
  {#key part}
    <Modal title={PARTS.find(([name]) => name === part)![1]} closeLabel="Back" width={560} onClose={() => (part = '')}>
      {#if part === 'quotes'}
        <Quotes postId={post.id} />
      {:else}
        <People postId={post.id} kind={part} />
      {/if}
    </Modal>
  {/key}
{:else}
  <Modal title="Activity" width={560} {onClose}>
    <div class="post-activity-post">
      <QuotedPost id={post.id} {post} still />
    </div>
    {#each PARTS as [name, label, icon] (name)}
      {const count = $derived(counts[name])}
      {#if count}
        <button type="button" class="post-activity-row" onclick={() => (part = name)}>
          <Icon name={icon} size={20} />
          <b>{label}</b>
          {count}
          <Icon name="ChevronRight" size={18} />
        </button>
      {:else if count === 0}
        <p class="post-activity-row">
          <Icon name={icon} size={20} />
          <b>{label}</b>0
        </p>
      {/if}
    {/each}
    <People postId={post.id} kind="" query={all} />
  </Modal>
{/if}
