<script lang="ts">
  import type { Language } from '#lib/features/about/language/language.ts';
  import { site as en } from '#lib/features/about/texts/en/site.ts';
  import { site as id } from '#lib/features/about/texts/id/site.ts';
  import type { Snippet } from 'svelte';
  import Clouds from './Clouds.svelte';
  import EndBox from './EndBox.svelte';
  import { nameOf } from './nameOf.ts';
  import PageHead from './PageHead.svelte';
  import { partOfApp } from './structured.ts';

  interface OwnPageProps {
    t: { title: string; description: string; heading: string; lead: string };
    path: string;
    language: Language;
    children: Snippet;
  }
  /** A page with a layout of its own: the head for machines, the blue top and the blue end. */
  let { t, path, language, children }: OwnPageProps = $props();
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
{@render children()}
<EndBox t={{ en, id }[language]} />
