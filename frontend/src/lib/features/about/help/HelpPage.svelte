<script lang="ts">
  import type { Language } from '#lib/features/about/language/language.ts';
  import Words from '#lib/features/about/reading/Words.svelte';
  import Clouds from '#lib/features/about/site/Clouds.svelte';
  import Contents from '#lib/features/about/site/Contents.svelte';
  import { nameOf } from '#lib/features/about/site/nameOf.ts';
  import PageHead from '#lib/features/about/site/PageHead.svelte';
  import Questions from '#lib/features/about/site/Questions.svelte';
  import { partOfApp, questions } from '#lib/features/about/site/structured.ts';
  import { help as en } from '#lib/features/about/texts/en/help.ts';
  import { help as id } from '#lib/features/about/texts/id/help.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { findQuestions } from './findQuestions.ts';

  let { language }: { language: Language } = $props();
  const t = $derived({ en, id }[language]);
  const path = '/about/help';
  let search = $state('');
  const parts = $derived(findQuestions(t.parts, search));
  const count = $derived(parts.reduce((sum, part) => sum + part.questions.length, 0));
  const said = $derived.by(() => {
    if (!search.trim()) return '';
    const text = count === 0 ? t.found.none : count === 1 ? t.found.one : t.found.many;
    return text.replace('{count}', String(count)).replace('{words}', search.trim());
  });
</script>

<PageHead
  {path}
  {language}
  title={t.title}
  description={t.description}
  structured={[
    ...partOfApp(path, nameOf(path, language), t.description, language),
    questions(
      t.parts.flatMap((part) => part.questions),
      language,
    ),
  ]}
/>

<section class="about-hero is-blue is-small">
  <Clouds />
  <h1>{t.heading}</h1>
  <div class="about-search" role="search">
    <label for="about-search">{t.search}</label>
    <div>
      <Icon name="Search" size={20} />
      <input
        id="about-search"
        type="search"
        enterkeyhint="search"
        autocomplete="off"
        maxlength="80"
        bind:value={search}
        onkeydown={(e) => {
          // The answers are there already. This puts the keyboard of the phone away.
          if (e.key === 'Enter') e.currentTarget.blur();
        }}
      />
    </div>
  </div>
</section>

<div class="about-reading">
  {#key parts.length}
    <Contents label={t.onPage} groups={[{ items: parts }]} />
  {/key}
  <div>
    <p class="about-found" role="status">{said}</p>
    {#each parts as { id, name, questions } (id)}
      <section {id}>
        <h2>{name}</h2>
        <Questions rows={questions} {language} />
      </section>
    {/each}
    <p class="about-ask"><Words text={t.lead} {language} /></p>
  </div>
</div>
