<script lang="ts">
  import { page } from '$app/state';
  import { languageOf } from '#lib/features/about/language/language.ts';
  import ReadingPage from '#lib/features/about/reading/ReadingPage.svelte';
  import { terms as en } from '#lib/features/about/texts/en/terms.ts';
  import { terms as id } from '#lib/features/about/texts/id/terms.ts';

  const language = $derived(languageOf(page.url));
</script>

<ReadingPage t={{ en, id }[language]} path="/about/terms" {language} />
