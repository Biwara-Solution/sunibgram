<script lang="ts">
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import { useJoinEvent } from './useJoinEvent.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import type { EventItem } from '#lib/features/events/event.ts';

  interface JoinButtonProps {
    event: EventItem;
    class?: string;
    label?: string;
  }
  let { event, class: className = '', label = 'Join' }: JoinButtonProps = $props();
  const { id, title, is_joined: isJoined } = $derived(event);
  const join = useJoinEvent(() => id);
  let asking = $state(false);
</script>

<button
  type="button"
  class={`button ${isJoined ? '' : 'is-solid'} ${className}`}
  aria-label={isJoined ? `Going. Leave ${title}?` : `${label}: ${title}`}
  {...offWhile(join.isPending)}
  onclick={() => (isJoined ? (asking = true) : join.mutate(true))}
>
  {isJoined ? 'Going' : label}
</button>
{#if asking}
  <Ask
    danger
    title="Not going any more?"
    text="The organiser sees one person fewer. You can join again."
    ok="Leave event"
    onOk={() => {
      join.mutate(false);
      asking = false;
    }}
    onClose={() => (asking = false)}
  />
{/if}
