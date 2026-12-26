<script lang="ts">
  import type { Language } from '#lib/features/about/language/language.ts';
  import Contents from '#lib/features/about/site/Contents.svelte';
  import { nameOf } from '#lib/features/about/site/nameOf.ts';
  import PageHead from '#lib/features/about/site/PageHead.svelte';
  import { partOfApp } from '#lib/features/about/site/structured.ts';
  import type { ReadingText } from '#lib/features/about/texts/page.ts';
  import Paragraphs from './Paragraphs.svelte';

  /** A page to read: what it says in short, then its parts on the left and their text on the right. */
  let { t, path, language }: { t: ReadingText; path: string; language: Language } = $props();
</script>

<PageHead
  {path}
  {language}
  title={t.title}
  description={t.description}
  structured={partOfApp(path, nameOf(path, language), t.description, language)}
/>

<section class="about-hero is-plain">
  <h1>{t.heading}</h1>
  <p>{t.lead}</p>
  <time datetime="2026-12">{t.changed}</time>
</section>

<section class="about-in-short">
  <h2>{t.short.title}</h2>
  <ul>
    {#each t.short.points as point (point)}
      <li>{point}</li>
    {/each}
  </ul>
</section>

<div class="about-reading is-text">
  <Contents label={t.onPage} groups={[{ items: t.parts }]} />
  <div>
    {#each t.parts as { id, name, text } (id)}
      <section {id}>
        <h2>{name}</h2>
        <Paragraphs {text} {language} />
      </section>
    {/each}
  </div>
</div>
