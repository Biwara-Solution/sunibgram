<script lang="ts">
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import Clouds from '#lib/features/about/site/Clouds.svelte';
  import Contents from '#lib/features/about/site/Contents.svelte';
  import EndBox from '#lib/features/about/site/EndBox.svelte';
  import { nameOf } from '#lib/features/about/site/nameOf.ts';
  import PageHead from '#lib/features/about/site/PageHead.svelte';
  import { partOfApp } from '#lib/features/about/site/structured.ts';
  import { news as en } from '#lib/features/about/texts/en/news.ts';
  import { site as siteEnglish } from '#lib/features/about/texts/en/site.ts';
  import { news as id } from '#lib/features/about/texts/id/news.ts';
  import { site as siteIndonesian } from '#lib/features/about/texts/id/site.ts';
  import { newsDate, newsMonth } from './newsDate.ts';

  let { language }: { language: Language } = $props();
  const t = $derived({ en, id }[language]);
  const path = '/about/news';
  const idOf = (number: string) => `v${number}`;
  const months = $derived(
    [...new Set(t.versions.map(({ date }) => newsMonth(date, language)))].map((name) => ({
      name,
      items: t.versions
        .filter(({ date }) => newsMonth(date, language) === name)
        .map(({ number, date }) => ({ id: idOf(number), name: number, before: String(Number(date.slice(8))) })),
    })),
  );
</script>

<PageHead
  {path}
  {language}
  title={t.title}
  description={t.description}
  structured={partOfApp(path, nameOf(path, language), t.description, language)}
/>

<section class="about-hero is-blue is-small">
  <Clouds />
  <h1>{t.heading}</h1>
  <p>{t.lead}</p>
</section>

<div class="about-reading is-versions">
  <Contents label={t.all} groups={months} />
  <div>
    {#each t.versions as { number, date, title, text, isTest, slug, changes } (number)}
      <section id={idOf(number)}>
        <p class="about-version">
          <b>{number}</b>
          <time datetime={date}>{newsDate(date, language)}</time>
          {#if isTest}<span>{t.test}</span>{/if}
        </p>
        <h2>{title}</h2>
        <p class="about-version-text">{text}</p>
        {#each changes as { kind, parts } (kind)}
          <div class="about-changes">
            <h3>{t.kinds[kind]}</h3>
            <div>
              {#each parts as { name, lines } (name)}
                {#if name}<h4>{name}</h4>{/if}
                <ul>
                  {#each lines as line (line)}
                    <li>{line}</li>
                  {/each}
                </ul>
              {/each}
            </div>
          </div>
        {/each}
        {#if slug}
          <a href={inLanguage(`${path}/${slug}`, language)} class="about-link">{t.read}</a>
        {/if}
      </section>
    {/each}
  </div>
</div>
<EndBox t={{ en: siteEnglish, id: siteIndonesian }[language]} />
