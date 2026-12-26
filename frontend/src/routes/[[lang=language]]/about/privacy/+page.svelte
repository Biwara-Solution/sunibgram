<script lang="ts">
  import { page } from '$app/state';
  import { languageOf } from '#lib/features/about/language/language.ts';
  import ReadingPage from '#lib/features/about/reading/ReadingPage.svelte';
  import { privacy as en } from '#lib/features/about/texts/en/privacy.ts';
  import { privacy as id } from '#lib/features/about/texts/id/privacy.ts';

  const language = $derived(languageOf(page.url));
</script>

<ReadingPage t={{ en, id }[language]} path="/about/privacy" {language} />
