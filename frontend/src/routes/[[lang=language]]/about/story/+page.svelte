<script lang="ts">
  import { page } from '$app/state';
  import StoryPage from '#lib/features/about/story/StoryPage.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
</script>

<StoryPage language={languageOf(page.url)} />
