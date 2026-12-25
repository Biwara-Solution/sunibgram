<script lang="ts">
  import { page } from '$app/state';
  import MissionPage from '#lib/features/about/mission/MissionPage.svelte';
  import { languageOf } from '#lib/features/about/language/language.ts';
</script>

<MissionPage language={languageOf(page.url)} />
