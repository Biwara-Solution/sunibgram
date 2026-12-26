<script lang="ts">
  import Demo from '#lib/features/about/demo/Demo.svelte';
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import OwnPage from '#lib/features/about/site/OwnPage.svelte';
  import { useCases as en } from '#lib/features/about/texts/en/useCases.ts';
  import { useCases as id } from '#lib/features/about/texts/id/useCases.ts';
  import { MediaQuery } from 'svelte/reactivity';
  import Icon from '#lib/ui/icon/Icon.svelte';

  let { language }: { language: Language } = $props();
  const t = $derived({ en, id }[language]);
  let chosen = $state(0);
  const week = $derived(t.weeks[chosen]!);

  /** Without room beside the list, the demo stands inside the open week. */
  const isNarrow = new MediaQuery('(max-width: 860px)', false);

  const choose = (e: MouseEvent, i: number) => {
    // One week is always open, because the demo shows it.
    if (i === chosen) return e.preventDefault();
    chosen = i;
    const { parentElement } = e.currentTarget as Element;
    // The week above closes and takes its demo along, so what was pressed would leave the screen.
    if (isNarrow.current) setTimeout(() => parentElement!.scrollIntoView());
  };
</script>

{#snippet demo()}
  {#key week.scene}
    <Demo {language} label={week.demo} scenes={[week.scene]} />
  {/key}
{/snippet}

<OwnPage {t} path="/about/use-cases" {language}>
  <section class="about-section about-weeks">
    <div>
      <h2>{t.choose}</h2>
      {#each t.weeks as { name, text, to, link }, i (i)}
        <details name="week" open={i === 0}>
          <summary onclick={(e) => choose(e, i)}>{name}<Icon name="ChevronDown" size={20} /></summary>
          <p>{text}</p>
          <a href={inLanguage(to!, language)} class="about-link">{link}</a>
          {#if isNarrow.current && i === chosen}{@render demo()}{/if}
        </details>
      {/each}
    </div>
    {#if !isNarrow.current}{@render demo()}{/if}
  </section>
</OwnPage>
