<script lang="ts">
  import { page } from '$app/state';
  import FeaturePage from '#lib/features/about/feature-page/FeaturePage.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
  import { communities as en } from '#lib/features/about/texts/en/communities.ts';
  import { communities as id } from '#lib/features/about/texts/id/communities.ts';

  const language = $derived(languageOf(page.url));
</script>

<FeaturePage t={{ en, id }[language]} path="/about/communities" {language} top="community" form="newCommunity" />
