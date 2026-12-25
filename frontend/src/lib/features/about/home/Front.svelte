<script lang="ts">
  import Demo from '#lib/features/about/demo/Demo.svelte';
  import { TOUR } from '#lib/features/about/demo/scenes.ts';
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import Clouds from '#lib/features/about/site/Clouds.svelte';
  import EndBox from '#lib/features/about/site/EndBox.svelte';
  import JoinButton from '#lib/features/about/site/JoinButton.svelte';
  import PageHead from '#lib/features/about/site/PageHead.svelte';
  import Questions from '#lib/features/about/site/Questions.svelte';
  import { aboutSunibgram, questions } from '#lib/features/about/site/structured.ts';
  import { home as homeEnglish } from '#lib/features/about/texts/en/home.ts';
  import { site as siteEnglish } from '#lib/features/about/texts/en/site.ts';
  import { home as homeIndonesian } from '#lib/features/about/texts/id/home.ts';
  import { site as siteIndonesian } from '#lib/features/about/texts/id/site.ts';
  import Campuses from './Campuses.svelte';
  import Facts from './Facts.svelte';
  import Globe from './Globe.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import type { IconName } from '#lib/ui/icon/icons.ts';

  let { language }: { language: Language } = $props();
  const t = $derived({ en: homeEnglish, id: homeIndonesian }[language]);
  const site = $derived({ en: siteEnglish, id: siteIndonesian }[language]);

  /** The buttons that the app itself has on that page. */
  const ICONS: IconName[][] = [
    ['Heart', 'MessageCircle', 'Repeat2', 'Share2', 'Bookmark'],
    ['Users', 'Pin', 'Shield'],
    ['Send', 'Mic', 'ImagePlus'],
    ['Calendar', 'MapPin', 'Clock'],
    ['GraduationCap', 'Columns', 'Plus'],
  ];
</script>

<PageHead
  path="/about"
  {language}
  title={t.title}
  description={t.description}
  structured={[
    ...aboutSunibgram(
      t.description,
      language,
      t.parts.cards.map((card) => card.name),
    ),
    questions(t.questions.rows, language),
  ]}
/>

<section class="about-hero is-blue is-front">
  <Clouds />
  <h1>{t.heading}</h1>
  <p>{t.lead}</p>
  <div class="about-buttons">
    <JoinButton join={t.join} openFeed={site.openFeed} />
  </div>
</section>

<section class="about-section is-front">
  <Demo {language} label={t.demo} scenes={TOUR} isWide />
</section>

<section class="about-section about-half">
  <div>
    <h2>{t.account.title}</h2>
    <p>{t.account.text}</p>
    <div class="about-buttons">
      <JoinButton join={site.join} openFeed={site.openFeed} />
    </div>
  </div>
  <Globe />
</section>

<section class="about-section">
  <h2>{t.parts.title}</h2>
  <ul class="about-cards">
    {#each t.parts.cards as { to, name, text, link }, i (to)}
      <li class={i === 0 ? 'is-blue' : undefined}>
        <h3>{name}</h3>
        <p>{text}</p>
        <div class="about-icons" aria-hidden="true">
          {#each ICONS[i] as icon (icon)}
            <span><Icon name={icon} size={18} /></span>
          {/each}
        </div>
        <a href={inLanguage(to, language)}>{link}</a>
      </li>
    {/each}
  </ul>
</section>

<Facts t={t.facts} />

<Campuses title={t.available} />

<section class="about-section about-split">
  <h2>{t.questions.title}</h2>
  <Questions rows={t.questions.rows} {language} />
</section>

<EndBox t={site} />
