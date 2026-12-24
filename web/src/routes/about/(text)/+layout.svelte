<script lang="ts">
  import type { Snippet } from 'svelte';
  import TextNav from '#lib/features/about/text/TextNav.svelte';

  let { children }: { children: Snippet } = $props();
</script>

<div class="about-text">
  <TextNav />
  <main class="prose">{@render children()}</main>
</div>
