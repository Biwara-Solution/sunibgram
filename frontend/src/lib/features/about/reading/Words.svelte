<script lang="ts">
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import { words } from './words.ts';

  let { text, language }: { text: string; language: Language } = $props();
  const address = (to: string) => (to.startsWith('/about') ? inLanguage(to, language) : to);
</script>

<!-- On one line: a space between the pieces would be a space in the text. -->
{#each words(text) as word, i (i)}{#if word.to}<a href={address(word.to)} class="about-link">{word.text}</a
    >{:else if word.isBold}<b>{word.text}</b>{:else}{word.text}{/if}{/each}
