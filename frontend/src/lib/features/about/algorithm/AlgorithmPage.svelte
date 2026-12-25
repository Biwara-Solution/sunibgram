<script lang="ts">
  import FeatureSection from '#lib/features/about/feature-page/FeatureSection.svelte';
  import type { Language } from '#lib/features/about/language/language.ts';
  import Piece from '#lib/features/about/pieces/Piece.svelte';
  import Answers from '#lib/features/about/site/Answers.svelte';
  import Clouds from '#lib/features/about/site/Clouds.svelte';
  import EndBox from '#lib/features/about/site/EndBox.svelte';
  import { MENU_ICONS } from '#lib/features/about/site/menuIcons.ts';
  import { nameOf } from '#lib/features/about/site/nameOf.ts';
  import PageHead from '#lib/features/about/site/PageHead.svelte';
  import SectionTabs from '#lib/features/about/site/SectionTabs.svelte';
  import { partOfApp } from '#lib/features/about/site/structured.ts';
  import { algorithm as en } from '#lib/features/about/texts/en/algorithm.ts';
  import { site as siteEnglish } from '#lib/features/about/texts/en/site.ts';
  import { algorithm as id } from '#lib/features/about/texts/id/algorithm.ts';
  import { site as siteIndonesian } from '#lib/features/about/texts/id/site.ts';
  import Age from './Age.svelte';
  import Turns from './Turns.svelte';
  import Weights from './Weights.svelte';

  let { language }: { language: Language } = $props();
  const t = $derived({ en, id }[language]);
  const site = $derived({ en: siteEnglish, id: siteIndonesian }[language]);
  const path = '/about/algorithm';
</script>

<PageHead
  {path}
  {language}
  title={t.title}
  description={t.description}
  structured={partOfApp(path, nameOf(path, language), t.description, language)}
/>

<section class="about-hero is-blue is-split">
  <Clouds />
  <div>
    <h1>{t.heading}</h1>
    <p>{t.lead}</p>
  </div>
  <Piece name="why" {language} isFirst />
</section>

<SectionTabs
  label={t.onPage}
  tabs={[t.weights, t.age, t.turns, ...t.sections].map((part) => ({
    id: part.id,
    name: part.tab,
    icon: MENU_ICONS[`${path}#${part.id}`]!,
  }))}
/>

<section id={t.weights.id} class="about-section about-chart">
  <div>
    <h2>{t.weights.name}</h2>
    <p>{t.weights.text}</p>
  </div>
  <Weights t={t.weights} />
  <p class="about-chart-note">{t.weights.note}</p>
</section>
<section id={t.age.id} class="about-section about-feature is-right">
  <div>
    <h2>{t.age.name}</h2>
    <p>{t.age.text}</p>
  </div>
  <Age t={t.age} />
</section>
<section id={t.turns.id} class="about-section about-chart">
  <div>
    <h2>{t.turns.name}</h2>
    <p>{t.turns.text}</p>
  </div>
  <Turns t={t.turns} />
</section>
{#each t.sections as { id, name, scene, demo, text, points }, i (id)}
  <FeatureSection {id} {name} {scene} {demo} {language} look={i === 0 ? 'left' : 'right'}>
    <p>{text}</p>
    <ul class="about-points">
      {#each points as point (point)}
        <li>{point}</li>
      {/each}
    </ul>
  </FeatureSection>
{/each}
<section class="about-section">
  <h2>{t.also.title}</h2>
  <Answers rows={t.also.rows} {language} />
</section>
<EndBox t={site} />
