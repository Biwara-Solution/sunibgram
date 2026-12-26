<script lang="ts">
  import { page } from '$app/state';
  import Front from '#lib/features/about/home/Front.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
</script>

<Front language={languageOf(page.url)} />
