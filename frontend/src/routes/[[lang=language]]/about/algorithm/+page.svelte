<script lang="ts">
  import { page } from '$app/state';
  import AlgorithmPage from '#lib/features/about/algorithm/AlgorithmPage.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
</script>

<AlgorithmPage language={languageOf(page.url)} />
