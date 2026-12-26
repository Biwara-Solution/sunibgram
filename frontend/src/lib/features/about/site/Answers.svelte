<script lang="ts">
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import type { LinkRow } from '#lib/features/about/texts/page.ts';

  /** Things that belong together, each with a large name and a short text, two in a row. */
  let { rows, language }: { rows: LinkRow[]; language: Language } = $props();
  const address = (to: string) => (to.startsWith('/') ? inLanguage(to, language) : to);
</script>

<dl class="about-answers">
  {#each rows as { name, text, to, link } (name)}
    <div>
      <dt>{name}</dt>
      <dd>
        {text}
        {#if to}<a href={address(to)} class="about-link">{link}</a>{/if}
      </dd>
    </div>
  {/each}
</dl>
