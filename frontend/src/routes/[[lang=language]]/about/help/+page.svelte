<script lang="ts">
  import { page } from '$app/state';
  import HelpPage from '#lib/features/about/help/HelpPage.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
</script>

<HelpPage language={languageOf(page.url)} />
