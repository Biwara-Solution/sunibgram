<script lang="ts">
  import type { Snippet } from 'svelte';
  import PostText from '#lib/features/posts/view/PostText.svelte';
  import { whenLines } from './eventTime.ts';
  import { photoSizes } from '#lib/platform/photos/photo.ts';
  import EventFact from './EventFact.svelte';

  interface EventTopProps {
    event: {
      title: string;
      description: string;
      location: string;
      start_time: string;
      end_time: string;
      banner_url?: string;
    };
    /** Who made it, and for whom. */
    by: Snippet;
    /** Something the reader has to know first, for example that it is cancelled. */
    notice?: Snippet;
    campus?: string;
    docs?: { name: string; url: string }[];
    /** More facts, under the place. */
    facts?: Snippet;
    /** The buttons. */
    children?: Snippet;
  }
  /** The top of the page of an event, on campus or in a community. */
  let { event, by, notice, campus, docs = [], facts, children }: EventTopProps = $props();
  const [when, until] = $derived(whenLines(event.start_time, event.end_time));
</script>

<section>
  {#if event.banner_url}
    <img
      src={event.banner_url}
      srcset={photoSizes(event.banner_url)}
      sizes="(max-width: 639px) 100vw, 620px"
      alt=""
      width={640}
      height={190}
      fetchpriority="high"
      class="event-poster"
    />
  {/if}
  <div class="event-head">
    <h2>{event.title}</h2>
    <p>{@render by()}</p>
  </div>
  {@render notice?.()}
  <EventFact icon="CalendarDays" title={when} text={until} />
  {#if event.location || campus}
    <EventFact icon="MapPin" title={event.location || campus!} text={event.location ? campus : undefined} />
  {/if}
  {#each docs as doc (doc.url)}
    <EventFact icon="FileText" title={doc.name} text="Added by the organiser">
      {#snippet action()}
        <a
          href={doc.url}
          target="_blank"
          rel="noopener noreferrer"
          class="button is-small"
          aria-label={`Open ${doc.name}`}
        >
          Open
        </a>
      {/snippet}
    </EventFact>
  {/each}
  {@render facts?.()}
  <div class="event-text">
    {#if event.description}
      <PostText text={event.description} full />
    {/if}
    {@render children?.()}
  </div>
</section>
