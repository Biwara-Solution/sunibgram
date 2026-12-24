<script lang="ts" module>
  import { useReactToCommunityEvent } from '#lib/hooks/useCommunityEvents.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import type { CommunityEvent } from '#lib/services/communityEvents.ts';

  const REACTIONS = ['👍', '❤️', '🎉', '😂', '😮', '😢'];
</script>

<script lang="ts">
  let { event }: { event: CommunityEvent } = $props();
  const react = useReactToCommunityEvent(() => event);
  const counts = $derived(new Map(event.reaction_summary.map((r) => [r.emoji, r.count])));
</script>

<div class="event-reactions" role="group" aria-label="Reactions">
  {#each [...new Set([...REACTIONS, ...counts.keys()])] as emoji (emoji)}
    {const count = $derived(counts.get(emoji) ?? 0)}{const isMine = $derived(event.my_reaction === emoji)}<button
      type="button"
      aria-pressed={isMine}
      aria-label={`${emoji} ${count}`}
      title={isMine ? 'Take your reaction back' : 'React'}
      {...offWhile(react.isPending)}
      onclick={() => react.mutate(emoji)}
    >
      {emoji}{#if count > 0}<span>{count}</span>{/if}
    </button>
  {/each}
</div>
