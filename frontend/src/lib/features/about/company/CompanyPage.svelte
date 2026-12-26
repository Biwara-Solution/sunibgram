<script lang="ts">
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import OwnPage from '#lib/features/about/site/OwnPage.svelte';
  import { company as en } from '#lib/features/about/texts/en/company.ts';
  import { company as id } from '#lib/features/about/texts/id/company.ts';

  let { language }: { language: Language } = $props();
  const t = $derived({ en, id }[language]);
  const address = (to: string) => (to.startsWith('/') ? inLanguage(to, language) : to);
</script>

<OwnPage {t} path="/about/company" {language}>
  <section class="about-section about-letter">
    <h2>{t.letter.title}</h2>
    <div>
      {#each t.letter.text as text (text)}
        <p>{text}</p>
      {/each}
      <p>{t.letter.from}</p>
    </div>
  </section>
  <section class="about-section">
    <h2>{t.contact.title}</h2>
    <ul class="about-contact">
      {#each t.contact.rows as { name, text, to, link } (name)}
        <li>
          <h3>{name}</h3>
          <p>{text}</p>
          {#if to}<a href={address(to)} class="about-link">{link}</a>{/if}
        </li>
      {/each}
    </ul>
  </section>
</OwnPage>
