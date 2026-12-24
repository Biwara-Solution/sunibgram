<script lang="ts">
  import type { Snippet } from 'svelte';
  import { clock, dayMonth, shortMonth, weekday } from '#lib/eventTime.ts';

  interface EventRowProps {
    event: { title: string; location: string; start_time: string };
    href: string;
    /** The place and the time, or what happened to the event. */
    second?: Snippet;
    third?: Snippet;
    /** For a list of events: a taller row with the weekday. */
    full?: boolean;
    /** Sits at the end of the row. */
    action?: Snippet;
  }
  /** The day in a small square, then the title, the place and the time. */
  let { event, href, second, third, full, action }: EventRowProps = $props();
  const { title, location, start_time: start } = $derived(event);
</script>

{#snippet link()}<a {href} class={full ? 'event-row is-full' : 'event-row'}>
    <span class="event-day">
      {parseInt(dayMonth(start))}
      <span>{shortMonth(start)}</span>
    </span>
    <span class="event-title">
      {title}
      <span>
        {#if second}
          {@render second?.()}
        {:else}
          {(full ? [`${weekday(start)} ${clock(start)}`, location] : [location, clock(start)])
            .filter(Boolean)
            .join(', ')}
        {/if}
      </span>
      {#if third}
        <span>{@render third?.()}</span>
      {/if}
    </span>
  </a>{/snippet}

{#if !full}
  {@render link()}
{:else}
  <div class="event-item">
    {@render link()}
    {@render action?.()}
  </div>
{/if}
