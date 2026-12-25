<script lang="ts">
  import { formatNewsDate, NEWS_ITEMS } from '#lib/features/about/news/news.ts';
</script>

<svelte:head>
  <title>News, Sunibgram</title>
  <meta name="description" content="What changed in Sunibgram." />
</svelte:head>

<h1>News</h1>
{#each [...NEWS_ITEMS].sort((a, b) => b.date.localeCompare(a.date)) as item (item.slug)}
  <article>
    <h2>
      <a href={`/about/news/${item.slug}`}>{item.title}</a>
    </h2>
    <p>{item.lede}</p>
    <time datetime={item.date}>{formatNewsDate(item.date)}</time>
  </article>
{/each}
