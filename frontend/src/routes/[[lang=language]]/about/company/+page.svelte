<script lang="ts">
  import { page } from '$app/state';
  import CompanyPage from '#lib/features/about/company/CompanyPage.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
</script>

<CompanyPage language={languageOf(page.url)} />
