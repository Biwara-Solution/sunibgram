<script lang="ts">
  import FeatureSection from '#lib/features/about/feature-page/FeatureSection.svelte';
  import { looks } from '#lib/features/about/feature-page/looks.ts';
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import Paragraphs from '#lib/features/about/reading/Paragraphs.svelte';
  import Clouds from '#lib/features/about/site/Clouds.svelte';
  import PageHead from '#lib/features/about/site/PageHead.svelte';
  import { article, partOfApp } from '#lib/features/about/site/structured.ts';
  import { news as en } from '#lib/features/about/texts/en/news.ts';
  import { news as id } from '#lib/features/about/texts/id/news.ts';
  import { newsDate } from './newsDate.ts';

  let { slug, language }: { slug: string; language: Language } = $props();
  const t = $derived({ en, id }[language]);
  const item = $derived(t.articles.find((one) => one.slug === slug)!);
  const number = $derived(t.versions.find((version) => version.slug === slug)!.number);
  const path = $derived(`/about/news/${slug}`);
  const back = $derived(inLanguage(`/about/news#v${number}`, language));
  const look = $derived(looks(item.parts.map((part) => part.scene)));
</script>

<PageHead
  {path}
  {language}
  title={`${item.title} | Sunibgram`}
  description={item.description}
  kind="article"
  structured={[article(path, item, language), partOfApp(path, item.title, item.description, language)[1]!]}
/>

<article>
  <header class="about-hero is-blue is-article">
    <Clouds />
    <p class="about-version"><b>{number}</b><time datetime={item.date}>{newsDate(item.date, language)}</time></p>
    <h1>{item.title}</h1>
    <p>{item.description}</p>
  </header>
  {#each item.parts as { name, text, scene, demo }, i (name)}
    {#if scene}
      <FeatureSection {name} {scene} demo={demo!} {language} look={look[i]!}>
        <Paragraphs {text} {language} />
      </FeatureSection>
    {:else}
      <section class="about-section about-split">
        <h2>{name}</h2>
        <Paragraphs {text} {language} />
      </section>
    {/if}
  {/each}
</article>
<p class="about-section about-back"><a href={back} class="about-link">{t.back}</a></p>
