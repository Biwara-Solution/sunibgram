<script lang="ts">
  import { page } from '$app/state';
  import FeaturePage from '#lib/features/about/feature-page/FeaturePage.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
  import { posts as en } from '#lib/features/about/texts/en/posts.ts';
  import { posts as id } from '#lib/features/about/texts/id/posts.ts';

  const language = $derived(languageOf(page.url));
</script>

<FeaturePage t={{ en, id }[language]} path="/about/posts" {language} top="poll" form="newPost" />
