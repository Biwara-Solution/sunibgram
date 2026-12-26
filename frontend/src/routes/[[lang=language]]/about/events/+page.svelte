<script lang="ts">
  import { page } from '$app/state';
  import FeaturePage from '#lib/features/about/feature-page/FeaturePage.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
  import { events as en } from '#lib/features/about/texts/en/events.ts';
  import { events as id } from '#lib/features/about/texts/id/events.ts';

  const language = $derived(languageOf(page.url));
</script>

<FeaturePage t={{ en, id }[language]} path="/about/events" {language} top="event" form="newEvent" />
