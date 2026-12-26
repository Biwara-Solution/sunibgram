<script lang="ts">
  import { page } from '$app/state';
  import UseCasesPage from '#lib/features/about/use-cases/UseCasesPage.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
</script>

<UseCasesPage language={languageOf(page.url)} />
