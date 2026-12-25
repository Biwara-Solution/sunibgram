<script lang="ts">
  import { page } from '$app/state';
  import FeaturePage from '#lib/features/about/feature-page/FeaturePage.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
  import { feeds as en } from '#lib/features/about/texts/en/feeds.ts';
  import { feeds as id } from '#lib/features/about/texts/id/feeds.ts';

  const language = $derived(languageOf(page.url));
</script>

<FeaturePage t={{ en, id }[language]} path="/about/feeds" {language} top="feeds" form="tabs" />
