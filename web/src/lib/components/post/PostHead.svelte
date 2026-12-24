<script lang="ts">
  import type { Snippet } from 'svelte';
  import FacultyTag from '#lib/components/shared/FacultyTag.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import { openedProfileFrom } from '#lib/openedFrom.ts';
  import type { FeedAuthor, FeedCommunity } from '#lib/services/threads.ts';

  interface PostHeadProps {
    id: number;
    author: FeedAuthor;
    community?: FeedCommunity;
    time: string;
    /** The exact time, for people who hover over the short one. */
    exactTime?: string;
    children?: Snippet;
  }
  let { id, author, community, time, exactTime, children }: PostHeadProps = $props();
</script>

<header class="post-head">
  <a href={`/profile/${author.id}`} class="post-name link" onclick={() => openedProfileFrom(author.id, id)}>
    {author.username}
  </a>
  <FacultyTag name={author.faculty?.faculty_name} />
  {#if community}
    <a href={`/communities/${community.id}`} class="post-community link">
      <Icon name="ChevronRight" size={13} aria-label="in" />
      <span class="truncate">{community.name}</span>
    </a>
  {/if}
  <a href={`/thread/${id}`} class="post-time link" title={exactTime}>
    {time}
  </a>
  {@render children?.()}
</header>
