<script lang="ts">
  import type { Language } from '#lib/features/about/language/language.ts';
  import Words from './Words.svelte';

  /** Paragraphs, and lists where a text is a list. */
  let { text, language }: { text: (string | string[])[]; language: Language } = $props();
</script>

<div class="about-prose">
  {#each text as block, i (i)}
    {#if typeof block === 'string'}
      <p><Words text={block} {language} /></p>
    {:else}
      <ul>
        {#each block as item (item)}
          <li><Words text={item} {language} /></li>
        {/each}
      </ul>
    {/if}
  {/each}
</div>
