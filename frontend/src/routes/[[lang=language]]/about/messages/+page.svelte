<script lang="ts">
  import { page } from '$app/state';
  import FeaturePage from '#lib/features/about/feature-page/FeaturePage.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
  import { messages as en } from '#lib/features/about/texts/en/messages.ts';
  import { messages as id } from '#lib/features/about/texts/id/messages.ts';

  const language = $derived(languageOf(page.url));
</script>

<FeaturePage t={{ en, id }[language]} path="/about/messages" {language} top="chat" />
