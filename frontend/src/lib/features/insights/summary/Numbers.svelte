<script lang="ts" module>
  import { decodeMentionsForEditing } from '#lib/features/people/mention/mentions.ts';
  import type { Insights, ViewPlace } from '#lib/features/insights/insights.ts';
  import { timeAgo } from '#lib/platform/time/time.ts';
  import NumberList from '#lib/features/insights/NumberList.svelte';
  import NumberRow from '#lib/features/insights/NumberRow.svelte';
  import { exact, since } from '#lib/features/insights/parts.ts';

  const PLACES: { place: ViewPlace; label: string; text?: string; always?: boolean }[] = [
    { place: 'for_you', label: 'For you', always: true },
    { place: 'following', label: 'Following', always: true },
    { place: 'profile', label: 'Your profile', always: true },
    { place: 'search', label: 'Search', always: true },
    { place: 'faculty', label: 'Faculty feed' },
    { place: 'other', label: 'Other places', text: 'Communities, events, own feeds and the page of a post' },
  ];

  function change({ views, views_before: before, counted_since }: Insights, days: number): string | null {
    if (counted_since) return since(counted_since);
    if (before === null) return null;
    const more = views - before;
    if (more === 0) return `The same as the ${days} days before`;
    return `${exact(Math.abs(more))} ${more > 0 ? 'more' : 'fewer'} than the ${days} days before`;
  }
</script>

<script lang="ts">
  let { data, days }: { data: Insights; days: number } = $props();
  const compared = $derived(change(data, days));
</script>

<div class="insight-views">
  <p>Views on your posts</p>
  <b>{exact(data.views)}</b>
  {#if compared}
    <p>{compared}</p>
  {/if}
</div>
<NumberList>
  <NumberRow label="Replies" text="People who answered" value={data.repliers} />
  <NumberRow label="Likes" value={data.likes} />
  <NumberRow label="Reposts and quotes" value={data.reposts} />
  <NumberRow label="New followers" value={data.new_followers} />
</NumberList>
{#if data.most_viewed.length > 0}
  <section>
    <h2 class="search-title">Most viewed</h2>
    <ol class="insight-posts">
      {#each data.most_viewed as post, i (post.id)}
        <li>
          <a href={`/insights/${post.id}`}>
            <b aria-hidden="true">{i + 1}</b>
            <span>
              <span class="insight-text">
                {decodeMentionsForEditing(post.content).text.trim() || 'A post without text'}
              </span>
              {timeAgo(post.created_at)}
            </span>
            <span>
              <b>{exact(post.views)}</b>
              {post.views === 1 ? 'view' : 'views'}
            </span>
          </a>
        </li>
      {/each}
    </ol>
  </section>
{/if}
<section>
  <h2 class="search-title">Where people found you</h2>
  <NumberList>
    {#each PLACES as { place, label, text, always } (place)}
      {#if always || (data.places[place] ?? 0) > 0}
        <NumberRow {label} {text} value={data.places[place] ?? 0} />
      {/if}
    {/each}
  </NumberList>
</section>
