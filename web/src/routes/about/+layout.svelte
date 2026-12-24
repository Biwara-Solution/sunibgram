<script lang="ts">
  import type { Snippet } from 'svelte';
  import AboutHeader from '#lib/features/about/home/AboutHeader.svelte';

  let { children }: { children: Snippet } = $props();
</script>

<div class="about">
  <AboutHeader />
  {@render children()}
  <footer class="about-footer">
    <div>
      <a href="/about/algorithm">How the feed works</a>
      <a href="/about/help">Help</a>
      <a href="/about/story">Our story</a>
      <a href="/about/news">News</a>
      <a href="/about/privacy">Privacy</a>
      <a href="/about/terms">Terms</a>
      <p>Built by students. Not an official BINUS product.</p>
    </div>
  </footer>
</div>
