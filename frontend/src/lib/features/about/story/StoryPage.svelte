<script lang="ts">
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import OwnPage from '#lib/features/about/site/OwnPage.svelte';
  import { story as en } from '#lib/features/about/texts/en/story.ts';
  import { story as id } from '#lib/features/about/texts/id/story.ts';
  import Answers from '#lib/features/about/site/Answers.svelte';

  let { language }: { language: Language } = $props();
  const t = $derived({ en, id }[language]);
</script>

<OwnPage {t} path="/about/story" {language}>
  <section class="about-section about-large">
    <h2>{t.begin.title}</h2>
    <p>{t.begin.large}</p>
    <p class="is-calm">{t.begin.text}</p>
  </section>
  <section class="about-section">
    <h2>{t.soFar.title}</h2>
    <ol class="about-line">
      {#each t.soFar.rows as { name, text, to, link } (name)}
        <li>
          <b>{name}</b>
          <div>
            <p>{text}</p>
            {#if to}<a href={inLanguage(to, language)} class="about-link">{link}</a>{/if}
          </div>
        </li>
      {/each}
    </ol>
  </section>
  <section class="about-section">
    <h2>{t.values.title}</h2>
    <Answers rows={t.values.rows} {language} />
  </section>
</OwnPage>
