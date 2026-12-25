<script lang="ts">
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import Piece from '#lib/features/about/pieces/Piece.svelte';
  import type { PieceName } from '#lib/features/about/pieces/pieces.ts';
  import Answers from '#lib/features/about/site/Answers.svelte';
  import OwnPage from '#lib/features/about/site/OwnPage.svelte';
  import { mission as en } from '#lib/features/about/texts/en/mission.ts';
  import { mission as id } from '#lib/features/about/texts/id/mission.ts';

  let { language }: { language: Language } = $props();
  const t = $derived({ en, id }[language]);
  /** What the app shows for each of the promises that can be seen. */
  const PROOF: PieceName[] = ['door', 'why', 'requests'];
</script>

<OwnPage {t} path="/about/mission" {language}>
  <section class="about-section about-question">
    <h2>{t.question.text}</h2>
    <div>
      {#each t.question.answers as answer (answer)}
        <p>{answer}</p>
      {/each}
    </div>
    <p>{t.question.circle}</p>
  </section>
  <section class="about-section about-promises">
    <h2>{t.promises.title}</h2>
    {#each t.promises.shown as { name, text, to, link }, i (name)}
      <div>
        <div>
          <h3>{name}</h3>
          <p>{text}</p>
          {#if to}<a href={inLanguage(to, language)} class="about-link">{link}</a>{/if}
        </div>
        <Piece name={PROOF[i]!} {language} />
      </div>
    {/each}
    <Answers rows={t.promises.others} {language} />
  </section>
  <section class="about-section about-large">
    <h2>{t.now.name}</h2>
    <p>{t.now.text}</p>
  </section>
</OwnPage>
