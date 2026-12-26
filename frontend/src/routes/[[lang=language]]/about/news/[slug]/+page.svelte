<script lang="ts">
  import { page } from '$app/state';
  import { languageOf } from '#lib/features/about/language/language.ts';
  import ArticlePage from '#lib/features/about/news/ArticlePage.svelte';
</script>

<ArticlePage slug={page.params.slug!} language={languageOf(page.url)} />
