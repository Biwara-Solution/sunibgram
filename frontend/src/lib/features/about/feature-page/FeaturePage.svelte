<script lang="ts">
  import type { Language } from '#lib/features/about/language/language.ts';
  import Piece from '#lib/features/about/pieces/Piece.svelte';
  import type { PieceName } from '#lib/features/about/pieces/pieces.ts';
  import Answers from '#lib/features/about/site/Answers.svelte';
  import Clouds from '#lib/features/about/site/Clouds.svelte';
  import EndBox from '#lib/features/about/site/EndBox.svelte';
  import { MENU_ICONS } from '#lib/features/about/site/menuIcons.ts';
  import { nameOf } from '#lib/features/about/site/nameOf.ts';
  import PageHead from '#lib/features/about/site/PageHead.svelte';
  import SectionTabs from '#lib/features/about/site/SectionTabs.svelte';
  import { partOfApp } from '#lib/features/about/site/structured.ts';
  import { site as siteEnglish } from '#lib/features/about/texts/en/site.ts';
  import { site as siteIndonesian } from '#lib/features/about/texts/id/site.ts';
  import type { FeatureText } from '#lib/features/about/texts/page.ts';
  import FeatureSection from './FeatureSection.svelte';
  import Limits from './Limits.svelte';
  import { looks } from './looks.ts';

  interface FeaturePageProps {
    t: FeatureText;
    path: string;
    language: Language;
    /** The piece of the app at the top. */
    top: PieceName;
    /** The window that the limits are about. */
    form?: PieceName;
  }
  /** One part of the app: what it does, and beside it the app doing it. */
  let { t, path, language, top, form }: FeaturePageProps = $props();
  const site = $derived({ en: siteEnglish, id: siteIndonesian }[language]);
  const look = $derived(looks(t.sections.map((section) => section.scene)));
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
  <Piece name={top} {language} isFirst />
</section>

<SectionTabs
  label={t.onPage}
  tabs={t.sections.map(({ id, tab }) => ({ id, name: tab, icon: MENU_ICONS[`${path}#${id}`]! }))}
/>

{#each t.sections as { id, scene, name, text, points, demo }, i (id)}
  <FeatureSection {id} {name} {scene} {demo} {language} look={look[i]!}>
    <p>{text}</p>
    <ul class="about-points">
      {#each points as point (point)}
        <li>{point}</li>
      {/each}
    </ul>
  </FeatureSection>
{/each}

{#if form}
  <Limits t={t.limits} piece={form} {language} />
{:else}
  <section class="about-section">
    <h2>{t.limits.title}</h2>
    <Answers rows={t.limits.rows} {language} />
  </section>
{/if}
<EndBox t={site} />
