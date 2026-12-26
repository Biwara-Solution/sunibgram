<script lang="ts">
  import type { Language } from '#lib/features/about/language/language.ts';
  import Words from '#lib/features/about/reading/Words.svelte';
  import type { Row } from '#lib/features/about/texts/page.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';

  /** Questions that open one by one. The answers are in the page from the start, so search engines read them. */
  let { rows, language }: { rows: Row[]; language: Language } = $props();
</script>

<div class="about-questions">
  {#each rows as { name, text } (name)}
    <details>
      <summary>{name}<Icon name="Plus" size={20} /></summary>
      <p><Words {text} {language} /></p>
    </details>
  {/each}
</div>
