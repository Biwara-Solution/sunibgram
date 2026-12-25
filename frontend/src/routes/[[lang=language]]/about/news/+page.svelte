<script lang="ts">
  import { page } from '$app/state';
  import { languageOf } from '#lib/features/about/language/language.ts';
  import ChangelogPage from '#lib/features/about/news/ChangelogPage.svelte';
</script>

<ChangelogPage language={languageOf(page.url)} />
